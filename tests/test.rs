#[cfg(feature = "__sync")]
pub use test as maybe_async_test;

use maybe_async::maybe_async;
#[cfg(feature = "__async")]
pub use tokio::test as maybe_async_test;

use bankid::config::{API_URL_TEST, CA_TEST};
use bankid::{
    client::BankID,
    config::{ConfigBuilder, Pkcs12},
    model::{
        AuthenticatePayloadBuilder, CallInitiator, CancelPayload, CollectPayload, PhoneAuthenticatePayloadBuilder,
        PhoneSignPayloadBuilder, RequirementBuilder, SignPayloadBuilder, StepUpMethod, WebBuilder,
    },
};

#[maybe_async]
#[maybe_async_test]
async fn test_authenticate() {
    let bank_id = client();

    let payload = AuthenticatePayloadBuilder::default()
        .end_user_ip("123.123.123.123".to_string())
        .build()
        .unwrap();

    bank_id.authenticate(payload).await.unwrap();
}

#[maybe_async]
#[maybe_async_test]
async fn test_authenticate_with_optional_fields() {
    let bank_id = client();

    let payload = AuthenticatePayloadBuilder::default()
        .end_user_ip("123.123.123.123".to_string())
        .return_risk(true)
        .return_url("https://bankid.example/auth#nonce=a3618c72".to_string())
        .web(
            WebBuilder::default()
                .referring_domain("example.com".to_string())
                .user_agent("Mozilla/5.0".to_string())
                .build()
                .unwrap(),
        )
        .requirement(
            RequirementBuilder::default()
                .step_up(vec![StepUpMethod::Mrtd, StepUpMethod::Face])
                .build()
                .unwrap(),
        )
        .build()
        .unwrap();

    let authenticate = bank_id.authenticate(payload).await.unwrap();

    cancel(&bank_id, authenticate.order_ref).await;
}

#[maybe_async]
#[maybe_async_test]
async fn test_sign() {
    let bank_id = client();

    let payload = SignPayloadBuilder::default()
        .end_user_ip("123.123.123.123".to_string())
        .user_visible_data("SGVsbG8gd29ybGQ=".to_string())
        .build()
        .unwrap();

    let sign = bank_id.sign(payload).await.unwrap();

    cancel(&bank_id, sign.order_ref).await;
}

#[maybe_async]
#[maybe_async_test]
async fn test_phone_authenticate() {
    let bank_id = client();

    let payload = PhoneAuthenticatePayloadBuilder::default()
        .personal_number(random_personal_number())
        .call_initiator(CallInitiator::RP)
        .build()
        .unwrap();

    let phone_authenticate = bank_id.phone_authenticate(payload).await.unwrap();

    cancel(&bank_id, phone_authenticate.order_ref).await;
}

#[maybe_async]
#[maybe_async_test]
async fn test_phone_sign() {
    let bank_id = client();

    let payload = PhoneSignPayloadBuilder::default()
        .personal_number(random_personal_number())
        .call_initiator(CallInitiator::User)
        .user_visible_data("SGVsbG8gd29ybGQ=".to_string())
        .build()
        .unwrap();

    let phone_sign = bank_id.phone_sign(payload).await.unwrap();

    cancel(&bank_id, phone_sign.order_ref).await;
}

#[maybe_async]
#[maybe_async_test]
async fn test_collect() {
    let bank_id = client();

    let payload = AuthenticatePayloadBuilder::default()
        .end_user_ip("123.123.123.123".to_string())
        .build()
        .unwrap();

    let authenticate = bank_id.authenticate(payload).await.unwrap();

    bank_id
        .collect(CollectPayload {
            order_ref: authenticate.order_ref,
        })
        .await
        .unwrap();
}

#[maybe_async]
#[maybe_async_test]
async fn test_cancel() {
    let bank_id = client();

    let payload = AuthenticatePayloadBuilder::default()
        .end_user_ip("123.123.123.123".to_string())
        .build()
        .unwrap();

    let authenticate = bank_id.authenticate(payload).await.unwrap();

    bank_id
        .cancel(CancelPayload {
            order_ref: authenticate.order_ref,
        })
        .await
        .unwrap();
}

#[maybe_async]
async fn cancel(bank_id: &BankID, order_ref: String) {
    bank_id.cancel(CancelPayload { order_ref }).await.unwrap();
}

/// Returns a valid personal number that is unlikely to have an order in progress in the shared test environment.
fn random_personal_number() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .subsec_nanos() as u64
        ^ std::process::id() as u64;
    let digits = format!(
        "{:02}{:02}{:02}{:03}",
        50 + nanos % 50,
        1 + (nanos / 50) % 12,
        1 + (nanos / 600) % 28,
        (nanos / 16800) % 1000
    );

    let sum: u32 = digits
        .chars()
        .map(|c| c.to_digit(10).unwrap())
        .enumerate()
        .map(|(i, d)| if i % 2 == 0 { (d * 2) / 10 + (d * 2) % 10 } else { d })
        .sum();

    format!("19{}{}", digits, (10 - sum % 10) % 10)
}

fn client() -> BankID {
    let pkcs12 = Pkcs12::Der {
        der: P12_TEST.to_vec(),
        password: "qwerty123".to_string(),
    };

    let config = ConfigBuilder::default()
        .pkcs12(pkcs12)
        .url(API_URL_TEST.to_string())
        .ca(CA_TEST.to_string())
        .build()
        .unwrap();

    BankID::new(config)
}

const P12_TEST: &[u8] = include_bytes!("../resources/testcert.p12");
