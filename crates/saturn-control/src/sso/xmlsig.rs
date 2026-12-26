// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Minimal XMLDSig verification for SAML assertions: enveloped RSA
//! signatures over an ID-referenced `<Assertion>`, with inclusive or
//! exclusive canonicalization (no comments, no XPath transforms).

use std::collections::BTreeMap;

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use rsa::RsaPublicKey;
use roxmltree::{Document, Node, NodeId};

use super::SsoError;
use super::crypto::RsaDigest;

const SAML_ASSERTION_NS: &str = "urn:oasis:names:tc:SAML:2.0:assertion";
const XMLDSIG_NS: &str = "http://www.w3.org/2000/09/xmldsig#";
const ENVELOPED_SIGNATURE: &str = "http://www.w3.org/2000/09/xmldsig#enveloped-signature";
const EXCLUSIVE_C14N: &str = "http://www.w3.org/2001/10/xml-exc-c14n#";
const INCLUSIVE_C14N: &str = "http://www.w3.org/TR/2001/REC-xml-c14n-20010315";

#[derive(Clone, Copy)]
enum C14nMode {
    Exclusive,
    Inclusive,
}

impl C14nMode {
    fn from_uri(uri: &str) -> Result<Self, SsoError> {
        match uri {
            EXCLUSIVE_C14N => Ok(Self::Exclusive),
            INCLUSIVE_C14N => Ok(Self::Inclusive),
            other => Err(SsoError::InvalidToken(format!(
                "Unsupported SAML canonicalization method: {other}"
            ))),
        }
    }
}

/// Verify the first enveloped XMLDSig signature over an assertion and return
/// the signed `<Assertion>` node. Only that verified node may be used for
/// identity and role extraction.
pub(super) fn verify_signed_assertion<'a, 'input>(
    doc: &'a Document<'input>,
    public_key: &RsaPublicKey,
) -> Result<(Node<'a, 'input>, NodeId), SsoError> {
    let signatures: Vec<Node<'a, 'input>> = doc
        .descendants()
        .filter(|node| {
            node.is_element()
                && node.tag_name().name() == "Signature"
                && node.tag_name().namespace() == Some(XMLDSIG_NS)
        })
        .collect();
    if signatures.is_empty() {
        return Err(SsoError::InvalidToken("SAML assertion is not signed".into()));
    }
    let mut last_error = SsoError::InvalidToken("SAML signature verification failed".into());
    for signature in signatures {
        match verify_signature(doc, signature, public_key) {
            Ok(assertion) => return Ok((assertion, signature.id())),
            Err(error) => last_error = error,
        }
    }
    Err(last_error)
}

fn verify_signature<'a, 'input>(
    doc: &'a Document<'input>,
    signature: Node<'a, 'input>,
    public_key: &RsaPublicKey,
) -> Result<Node<'a, 'input>, SsoError> {
    let signed_info = child_element(signature, "SignedInfo")?;
    let signature_value_node = child_element(signature, "SignatureValue")?;
    let canonicalization = child_element(signed_info, "CanonicalizationMethod")?
        .attribute("Algorithm")
        .ok_or_else(|| SsoError::InvalidSamlXml)?;
    let signed_info_mode = C14nMode::from_uri(canonicalization)?;
    let signature_method = child_element(signed_info, "SignatureMethod")?
        .attribute("Algorithm")
        .ok_or_else(|| SsoError::InvalidSamlXml)?;
    let signature_digest = RsaDigest::for_xml_signature(signature_method).ok_or_else(|| {
        SsoError::InvalidToken(format!(
            "Unsupported SAML signature method: {signature_method}"
        ))
    })?;

    let references: Vec<Node<'a, 'input>> = signed_info
        .children()
        .filter(|node| is_element(node, "Reference"))
        .collect();
    if references.len() != 1 {
        return Err(SsoError::InvalidSamlXml);
    }
    let reference = references[0];
    let uri = reference
        .attribute("URI")
        .ok_or_else(|| SsoError::InvalidSamlXml)?;
    let id = uri
        .strip_prefix('#')
        .filter(|id| !id.is_empty())
        .ok_or_else(|| SsoError::InvalidToken("SAML signature reference must target an ID".into()))?;

    let mut enveloped = false;
    let mut reference_mode = C14nMode::Inclusive;
    if let Some(transforms) = optional_child_element(reference, "Transforms") {
        for transform in transforms
            .children()
            .filter(|node| is_element(node, "Transform"))
        {
            let algorithm = transform.attribute("Algorithm").unwrap_or_default();
            if algorithm == ENVELOPED_SIGNATURE {
                enveloped = true;
            } else if algorithm == EXCLUSIVE_C14N {
                reference_mode = C14nMode::Exclusive;
            } else if algorithm == INCLUSIVE_C14N {
                reference_mode = C14nMode::Inclusive;
            } else {
                return Err(SsoError::InvalidToken(format!(
                    "Unsupported SAML reference transform: {algorithm}"
                )));
            }
        }
    }
    if !enveloped {
        return Err(SsoError::InvalidToken(
            "SAML signature is missing the enveloped-signature transform".into(),
        ));
    }

    let digest_method = child_element(reference, "DigestMethod")?
        .attribute("Algorithm")
        .ok_or_else(|| SsoError::InvalidSamlXml)?;
    let digest_algorithm = RsaDigest::for_xml_digest(digest_method).ok_or_else(|| {
        SsoError::InvalidToken(format!(
            "Unsupported SAML digest method: {digest_method}"
        ))
    })?;
    let expected_digest = decode_base64_text(
        child_element(reference, "DigestValue")?
            .text()
            .unwrap_or_default(),
    )?;

    let assertion = doc
        .descendants()
        .find(|node| {
            node.is_element()
                && node.tag_name().name() == "Assertion"
                && node.tag_name().namespace() == Some(SAML_ASSERTION_NS)
                && node_id_attribute(*node) == Some(id)
                && node.descendants().any(|child| child.id() == signature.id())
        })
        .ok_or_else(|| {
            SsoError::InvalidToken(
                "SAML signature does not reference its enclosing assertion".into(),
            )
        })?;

    let canonical_assertion = canonicalize(doc, assertion, reference_mode, Some(signature.id()));
    let actual_digest = digest_algorithm.digest(canonical_assertion.as_bytes());
    if actual_digest != expected_digest {
        return Err(SsoError::InvalidToken(
            "SAML assertion digest mismatch".into(),
        ));
    }

    let canonical_signed_info = canonicalize(doc, signed_info, signed_info_mode, None);
    let signature_bytes =
        decode_base64_text(signature_value_node.text().unwrap_or_default())?;
    if !signature_digest.verify(
        public_key,
        canonical_signed_info.as_bytes(),
        &signature_bytes,
    ) {
        return Err(SsoError::InvalidToken(
            "SAML signature verification failed".into(),
        ));
    }
    Ok(assertion)
}

fn node_id_attribute<'a, 'input>(node: Node<'a, 'input>) -> Option<&'a str> {
    node.attribute("ID")
        .or_else(|| node.attribute("Id"))
        .or_else(|| node.attribute("id"))
}

fn is_element(node: &Node<'_, '_>, local_name: &str) -> bool {
    node.is_element()
        && node.tag_name().name() == local_name
        && node.tag_name().namespace() == Some(XMLDSIG_NS)
}

fn child_element<'a, 'input>(
    parent: Node<'a, 'input>,
    local_name: &str,
) -> Result<Node<'a, 'input>, SsoError> {
    optional_child_element(parent, local_name).ok_or(SsoError::InvalidSamlXml)
}

fn optional_child_element<'a, 'input>(
    parent: Node<'a, 'input>,
    local_name: &str,
) -> Option<Node<'a, 'input>> {
    parent
        .children()
        .find(|node| is_element(node, local_name))
}

fn decode_base64_text(text: &str) -> Result<Vec<u8>, SsoError> {
    let clean: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    STANDARD.decode(clean).map_err(|_| {
        SsoError::InvalidToken("SAML signature block has invalid base64".into())
    })
}

fn canonicalize(
    doc: &Document<'_>,
    node: Node<'_, '_>,
    mode: C14nMode,
    skip: Option<NodeId>,
) -> String {
    let mut out = String::new();
    let rendered = BTreeMap::new();
    write_node(doc, node, mode, skip, &rendered, &mut out);
    out
}

fn write_node(
    doc: &Document<'_>,
    node: Node<'_, '_>,
    mode: C14nMode,
    skip: Option<NodeId>,
    inherited: &BTreeMap<String, String>,
    out: &mut String,
) {
    if skip == Some(node.id()) {
        return;
    }
    if node.is_element() {
        write_element(doc, node, mode, skip, inherited, out);
    } else if node.is_text() {
        out.push_str(&escape_text(node.text().unwrap_or_default()));
    } else if let Some(pi) = node.pi() {
        out.push_str("<?");
        out.push_str(pi.target);
        if let Some(value) = pi.value.filter(|value| !value.is_empty()) {
            out.push(' ');
            out.push_str(value);
        }
        out.push_str("?>");
    }
}

fn write_element(
    doc: &Document<'_>,
    node: Node<'_, '_>,
    mode: C14nMode,
    skip: Option<NodeId>,
    inherited: &BTreeMap<String, String>,
    out: &mut String,
) {
    let qname = element_qname(doc, node);
    let mut rendered = inherited.clone();
    let declarations = collect_declarations(doc, node, &qname, mode, &mut rendered);

    out.push('<');
    out.push_str(&qname);
    for (prefix, uri) in declarations {
        if prefix.is_empty() {
            out.push_str(" xmlns=\"");
        } else {
            out.push_str(" xmlns:");
            out.push_str(&prefix);
            out.push_str("=\"");
        }
        out.push_str(&escape_attr(&uri));
        out.push('"');
    }

    let source = doc.input_text();
    let mut attributes: Vec<(String, String, String, String)> = node
        .attributes()
        .map(|attribute| {
            let qname = source[attribute.range_qname()].to_string();
            (
                attribute.namespace().unwrap_or_default().to_string(),
                attribute.name().to_string(),
                qname,
                attribute.value().to_string(),
            )
        })
        .collect();
    attributes.sort_by(|left, right| (&left.0, &left.1).cmp(&(&right.0, &right.1)));
    for (_, _, qname, value) in attributes {
        out.push(' ');
        out.push_str(&qname);
        out.push_str("=\"");
        out.push_str(&escape_attr(&value));
        out.push('"');
    }

    out.push('>');
    for child in node.children() {
        write_node(doc, child, mode, skip, &rendered, out);
    }
    out.push_str("</");
    out.push_str(&qname);
    out.push('>');
}

fn collect_declarations(
    doc: &Document<'_>,
    node: Node<'_, '_>,
    qname: &str,
    mode: C14nMode,
    rendered: &mut BTreeMap<String, String>,
) -> BTreeMap<String, String> {
    let mut declarations = BTreeMap::new();
    match mode {
        C14nMode::Exclusive => {
            let mut used = vec![prefix_of(qname).unwrap_or_default().to_string()];
            let source = doc.input_text();
            for attribute in node.attributes() {
                let attribute_qname = &source[attribute.range_qname()];
                if let Some(prefix) = prefix_of(attribute_qname) {
                    if prefix != "xml" && !used.iter().any(|p| p == prefix) {
                        used.push(prefix.to_string());
                    }
                }
            }
            for prefix in used {
                if prefix == "xml" {
                    continue;
                }
                let lookup = if prefix.is_empty() {
                    None
                } else {
                    Some(prefix.as_str())
                };
                let uri = node.lookup_namespace_uri(lookup).unwrap_or_default().to_string();
                if !prefix.is_empty() && uri.is_empty() {
                    continue;
                }
                let current = rendered.get(&prefix).cloned().unwrap_or_default();
                if current != uri {
                    declarations.insert(prefix.clone(), uri.clone());
                    rendered.insert(prefix, uri);
                }
            }
        }
        C14nMode::Inclusive => {
            for namespace in node.namespaces() {
                let prefix = namespace.name().unwrap_or_default().to_string();
                if prefix == "xml" {
                    continue;
                }
                let uri = node
                    .lookup_namespace_uri(namespace.name())
                    .unwrap_or(namespace.uri())
                    .to_string();
                if rendered.get(&prefix).map(String::as_str) != Some(uri.as_str()) {
                    declarations.insert(prefix.clone(), uri.clone());
                    rendered.insert(prefix, uri);
                }
            }
        }
    }
    declarations
}

fn element_qname(doc: &Document<'_>, node: Node<'_, '_>) -> String {
    let range = node.range();
    let source = &doc.input_text()[range.start..range.end];
    let rest = source.strip_prefix('<').unwrap_or(source);
    let end = rest
        .find(|c: char| c.is_whitespace() || c == '/' || c == '>')
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

fn prefix_of(qname: &str) -> Option<&str> {
    qname.split_once(':').map(|(prefix, _)| prefix)
}

fn escape_text(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#xD;"),
            other => out.push(other),
        }
    }
    out
}

fn escape_attr(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#x9;"),
            '\n' => out.push_str("&#xA;"),
            '\r' => out.push_str("&#xD;"),
            other => out.push(other),
        }
    }
    out
}
