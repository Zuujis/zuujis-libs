//! Round trips of the actual draft, including complete inline JSON objects.
#![forbid(unsafe_code)]

use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use zuujis_api::{account::Account, signin::*, storage::*, *};

fn examples(doc: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut block = None;
    for line in doc.lines() {
        let line = line.trim();
        if line == "```json" {
            block = Some(String::new());
        } else if let Some(buf) = &mut block {
            if line == "```" {
                result.push(block.take().expect("open JSON fence"));
            } else {
                buf.push_str(line);
                buf.push('\n');
            }
        } else {
            for span in line.split('`').skip(1).step_by(2) {
                // The upload answer also has a schematic object with an unquoted ellipsis.
                if span.starts_with('{') && span.ends_with('}') && !span.contains("{ … }") {
                    result.push(span.into());
                }
            }
        }
    }
    assert!(block.is_none());
    result
}

fn round_trip<T: Serialize + DeserializeOwned>(input: String) {
    let value: T = serde_json::from_str(&input).expect("documented wire type");
    let expected: Value = serde_json::from_str(&input).expect("valid JSON example");
    assert_eq!(serde_json::to_value(value).expect("serializable"), expected);
}

macro_rules! check_examples {
    ($doc:literal, $($ty:ty),+ $(,)?) => {{
        let mut examples = examples(include_str!($doc)).into_iter();
        $(round_trip::<$ty>(examples.next().expect("missing example"));)*
        assert!(examples.next().is_none(), "uncovered example");
    }}
}

#[test]
fn documented_json() {
    check_examples!("../../../docs/api/README.md", ErrorBody, OAuthError, Discovery);
    check_examples!("../../../docs/api/signin.md", DeviceCode, TokenResponse, Account);
    check_examples!(
        "../../../docs/api/storage.md",
        Item,
        SignedStep,
        Connections,
        ItemPage,
        PathRequest,
        Download,
        ErrorBody,
        UploadRequest,
        UploadRequest,
        Upload,
        PartsRequest,
        PartSteps,
        UploadStatus,
        Empty,
        PathRequest,
        MoveRequest,
        Moved,
        DeleteRequest,
        Deleted,
    );
}

#[test]
fn compatibility_and_preconditions() {
    assert!(serde_json::from_value::<Empty>(json!({"extra": 1})).is_err());
    assert!(serde_json::from_value::<PathRequest>(json!({"path": "x", "extra": false})).is_err());
    assert!(serde_json::from_value::<UploadRequest>(json!({"path":"x","size":0})).is_err());
    let value: Connection = serde_json::from_value(json!({
        "id":"c", "name":"example", "kind":"future", "can":{"write":false,"upload_in_parts":false,"new":{"limit":2}},
        "folders":null, "extra":true
    }))
    .expect("additive response");
    assert!(matches!(value.kind, ConnectionKind::Other(_)));
    let error: ErrorDetail = serde_json::from_value(json!({"code":"future","message":"example"})).expect("new code");
    assert!(matches!(error.code, ErrorCode::Other(_)));
    for path in ["/", "/f", "f//", "a//b", ".", "../a", "a/./", "a/..", "a\u{80}", "a\n"] {
        assert!(Path::try_from(path.to_owned()).is_err());
    }
    assert!(Path::try_from("é".repeat(512)).is_ok());
    assert!(Path::try_from("é".repeat(513)).is_err());
    assert!(Path::try_from(String::new()).expect("root").is_folder());
}

#[cfg(feature = "signin")]
#[test]
fn pkce_and_callback() {
    let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
    let challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
    assert!(verify(verifier, challenge));
    assert!(!verify(verifier, "wrong"));
    let pkce = Pkce::generate().expect("OS randomness");
    let query = pkce.authorize(ClientId::ZuujisOther, std::num::NonZeroU16::MIN, Scopes(vec![Scope::AccountProfile]));
    assert!(verify(pkce.verifier.expose(), &query.code_challenge));
    let state = Secret::new("sample");
    assert!(
        matches!(parse_callback("/callback?code=c%2Bd&state=sample", &state), Ok(Callback::Code(c)) if c.expose()=="c+d")
    );
    assert!(matches!(
        parse_callback("/callback?state=sample&error=access_denied", &state),
        Ok(Callback::Error(OAuthCode::AccessDenied))
    ));
    for target in [
        "/?code=x&state=sample",
        "/callback?code=x",
        "/callback?code=x&state=wrong",
        "/callback?state=sample&code=x&error=no",
        "/callback?state=sample&state=sample&code=x",
    ] {
        assert!(parse_callback(target, &state).is_err());
    }
}

#[cfg(feature = "client")]
#[test]
fn oauth_form_contract() {
    let forms = [
        "grant_type=refresh_token&refresh_token=a%2Bb&client_id=zuujis-cli",
        "grant_type=authorization_code&code=c&redirect_uri=return&client_id=zuujis-other&code_verifier=v",
        "grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Adevice_code&device_code=d&client_id=zuujis-finder",
    ];
    for form in forms {
        let request: TokenRequest = serde_urlencoded::from_str(form).expect("valid grant");
        let encoded = serde_urlencoded::to_string(request).expect("encode grant");
        let fields = |s: &str| {
            url::form_urlencoded::parse(s.as_bytes()).into_owned().collect::<std::collections::BTreeMap<_, _>>()
        };
        assert_eq!(fields(form), fields(&encoded));
        assert!(serde_urlencoded::from_str::<TokenRequest>(&format!("{form}&extra=true")).is_err());
    }
    let request = DeviceRequest {
        client_id: ClientId::ZuujisDesktop,
        scope: Scopes(vec![Scope::AccountProfile, Scope::StorageRead]),
    };
    assert_eq!(
        serde_urlencoded::to_string(request).expect("device form"),
        "client_id=zuujis-desktop&scope=account%3Aprofile+storage%3Aread"
    );
}
