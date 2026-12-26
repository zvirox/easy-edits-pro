// SPDX-License-Identifier: AGPL-3.0-or-later
// Copyright (c) 2025-2026 zvirox and the Easy Edits Pro authors
// Also available under the EEP commercial licence — see LICENSING.md
//! Test-only RSA key/certificate fixtures and JWT helpers for the SSO tests.
//! The private key below is a public test fixture and is never used by the
//! runtime authentication paths.

use rsa::pkcs8::DecodePrivateKey;
use rsa::{RsaPrivateKey, RsaPublicKey};
use serde_json::{Value, json};

use super::crypto::{RsaDigest, encode_jwk_component};

const TEST_PRIVATE_KEY_PEM: &str = "-----BEGIN PRIVATE KEY-----
MIIEuwIBADANBgkqhkiG9w0BAQEFAASCBKUwggShAgEAAoIBAQDPlZnNLpTS+iMH
GOLZqOux6euur8+kfbokk6EeJvD38s1luPYkvhuyvD5IPtQ2DtWie9KC/dQwTHQz
In1931Qnonty0F98iuzO4S4tSIBrsn+30IHYiYiY2kzqkNJ8pd4R4jN5Ax+reZxZ
eDfsFjP6ed3oIclRUMGdWHnkj/OZ+nbcFLvsgzLSqZboUVL99H0eH2u9ie76QgPP
Xf3YMrcCC1D1kkZ3o+MN0n7ciBgGB7yFt67/4UmCN0cFnm33MarR2jkL33zJ5jrs
kz0R88m56KyAhnWc9k7HFFPG7RgNhKuOcHbTqS5jLKGMK1Z4qzzj5zUrcMKOwa8V
4G/JecR7AgMBAAECggEAHVhAID3MAxEiP4AYnX1gKEvxqcWnvFCbrk0CU0FdAigc
OhuODD6lqrwqr8rV8/hf4fLQHP1l8Bf2uz3OcKtP+bRh8CadwPzgohQ6E2Oy58aZ
gHIk0OgMW9NMWUJ0xvMps+x+q0YyRWrRG+K/QQwYd/mfUY/pJioc3LHjtVhWLvd0
YTIsdpXk7fJ5SBoLULE8uP7lHIsWpQ2Crs31zBH7jhMFFWxVlRvyQU3z+IaYUaGb
xcyEM8i27vurId9NNKtPnz5zoLnJaO+/3odEiPhP5nV9oBO3+sKn/4qcPDUBrFkG
TGEAdDlAPHVsdTR9BXorJPajU20PednlRAankpgZNQKBgQD2VECEq8J+u/moUO5r
IlSFIjxp5PCL9ET1EXdahRtru5RQiA6nKXzRhe3k0oKIyMQQw5ofPEIEWRtQ/UAc
OR8oH7l05DxLsC9EzP5zjQehIPlOWQMWDmCMfpszyU7S/+Qt/IjPgiNYuwqPWfl+
GvBxpAoGk7+V2Axz21Se+FAZXQKBgQDXu/EvGB+QoHqKOoFGpOlOrI0NxWqyXaXb
bwGv8BqpZz+iyIYKOvKD9pwu+mhZeWwH2H1c6YzDp/PnnwytZlpYvAvE6OoUMNo2
PJBSo2Qyd+5ib3xoib7eZMB6VvmAVCOkukgDInIF91Y6vjWY0Aob+Uh7+abl7Aq8
iVePZ4T/twKBgBqtwVcdKzGCtmVuboQX8cOBk718WDkwOY+5Vo3tQK0IYeXe9odQ
TP58XOmdixm5dNLD/JtJcXT7GaRJ6XmlDiTQWsu4NHeWG2h+M0jci2j+I0JDDbyD
zh0pUTHoqarcoCAC6+Zdl+pyR5CDFCx+SnBkbdmMgwF9psudg6q8BiDZAoGBANPL
O1kUwchnBGa4UTpdpH8Mf95JNhquPapULL/hZQtyxdK2MoHQpU5QybyFMfTFc/2v
2ENjNkLPnHCEgRmrJn9+/b7vOv9fhptAkh/PMQsrGumgse6fbLdBCoYQ5RnLgMKz
7wbExlR9IjbBjjTb6VDVRwgPbH7FYTT/UOsEolm5An8kLeBxmWC4EsQn7365sh8Y
fTDXCG0E1bjCTtL/lXKrZ3k9KkQM3/JHfouLmi4SMbi8iP8ADKKlgnE0e4B2XRt1
W8jKD1IxxAnLNL9tcx1vUBMpArbPeMxjCD+lKdtFI7X+7BqNdkl9bp/44BOX5mlJ
a+HQu+cygA4kbl6309J4
-----END PRIVATE KEY-----";

const TEST_CERTIFICATE_DER_B64: &str = "MIIC8DCCAdigAwIBAgIUZ1rf0Ux/GTL2r9moKA7Nxzt43KkwDQYJKoZIhvcNAQELBQAwFzEVMBMGA1UEAwwMRUVQIFRlc3QgSWRQMCAXDTI2MTIyNjE2NDEwNVoYDzIxMjYxMjAyMTY0MTA1WjAXMRUwEwYDVQQDDAxFRVAgVGVzdCBJZFAwggEiMA0GCSqGSIb3DQEBAQUAA4IBDwAwggEKAoIBAQDPlZnNLpTS+iMHGOLZqOux6euur8+kfbokk6EeJvD38s1luPYkvhuyvD5IPtQ2DtWie9KC/dQwTHQzIn1931Qnonty0F98iuzO4S4tSIBrsn+30IHYiYiY2kzqkNJ8pd4R4jN5Ax+reZxZeDfsFjP6ed3oIclRUMGdWHnkj/OZ+nbcFLvsgzLSqZboUVL99H0eH2u9ie76QgPPXf3YMrcCC1D1kkZ3o+MN0n7ciBgGB7yFt67/4UmCN0cFnm33MarR2jkL33zJ5jrskz0R88m56KyAhnWc9k7HFFPG7RgNhKuOcHbTqS5jLKGMK1Z4qzzj5zUrcMKOwa8V4G/JecR7AgMBAAGjMjAwMB0GA1UdDgQWBBRdNe51gODdde4xZoGDkr/cBqbbyzAPBgNVHRMBAf8EBTADAQH/MA0GCSqGSIb3DQEBCwUAA4IBAQA4UqEFhwVwZ3uobfhfK3mHMYkIG9v0xQLtepxnhunosugUGwJ5NuuvqVi55L+HauH3rxqmIJCFJQgrrzJKidUFU0WGuMUz1ZZhgFVXodio8LcToMviWvnjglERbImsaj/yUjW6U56oLdms+s8GK13afcYy03ucQHnZa6XwgA0qVJ4/IBWpyjiW3MVw+XxacjS0m9vY67cKQLS+KaO0yTSlEyrHrfy4HBW5tHyhSre9R8ZXys3wylfURfoQBRnmbX9Zzo3U26SncOyf7S9RLCK2Ymw6PZuo5AiAuwV4Vru5iR05y9IuFjUdAl+FuFpNNC1zPu/e8eeDOBDFFraKu36U";

const TEST_KEY_ID: &str = "eep-test-key";

pub fn test_private_key() -> RsaPrivateKey {
    RsaPrivateKey::from_pkcs8_pem(TEST_PRIVATE_KEY_PEM).expect("embedded test key is valid")
}

pub fn test_public_key() -> RsaPublicKey {
    RsaPublicKey::from(&test_private_key())
}

pub fn test_idp_certificate() -> String {
    TEST_CERTIFICATE_DER_B64.to_string()
}

pub fn test_jwks() -> Value {
    let key = test_public_key();
    let (n, e) = super::crypto::public_key_jwk(&key);
    json!({
        "keys": [{
            "kty": "RSA",
            "kid": TEST_KEY_ID,
            "use": "sig",
            "alg": "RS256",
            "n": n,
            "e": e
        }]
    })
}

pub fn create_test_jwt(claims: &Value) -> String {
    let header = json!({"alg": "RS256", "typ": "JWT", "kid": TEST_KEY_ID});
    let encoded_header = encode_jwk_component(header.to_string().as_bytes());
    let encoded_payload = encode_jwk_component(claims.to_string().as_bytes());
    let signing_input = format!("{encoded_header}.{encoded_payload}");
    let signature = RsaDigest::Sha256
        .sign(&test_private_key(), signing_input.as_bytes())
        .expect("sign test JWT");
    format!("{signing_input}.{}", encode_jwk_component(&signature))
}

pub fn create_unsigned_test_jwt(claims: &Value) -> String {
    let header = json!({"alg": "RS256", "typ": "JWT", "kid": TEST_KEY_ID});
    let encoded_header = encode_jwk_component(header.to_string().as_bytes());
    let encoded_payload = encode_jwk_component(claims.to_string().as_bytes());
    let fake_signature = encode_jwk_component(b"not-a-real-signature");
    format!("{encoded_header}.{encoded_payload}.{fake_signature}")
}
