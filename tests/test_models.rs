use bankid::model::*;

#[test]
fn test_authenticate() {
    let json_str = r#"{"orderRef":"1b9839fe-9b79-4b71-8534-618f4c7ea12b","autoStartToken":"f70c5c18-9a0c-4299-93b8-ed7b0fc4bb0d","qrStartToken":"82a40faa-9cb1-4acc-a7fd-bd76b0aaf6c6","qrStartSecret":"843050ed-0a4c-4135-b33c-acc08783a61b"}"#;

    let authenticate: Authenticate = serde_json::from_str(json_str).unwrap();

    assert_eq!(
        "1b9839fe-9b79-4b71-8534-618f4c7ea12b".to_string(),
        authenticate.order_ref
    );
    assert_eq!(
        "f70c5c18-9a0c-4299-93b8-ed7b0fc4bb0d".to_string(),
        authenticate.auto_start_token
    );
    assert_eq!(
        "82a40faa-9cb1-4acc-a7fd-bd76b0aaf6c6".to_string(),
        authenticate.qr_start_token
    );
    assert_eq!(
        "843050ed-0a4c-4135-b33c-acc08783a61b".to_string(),
        authenticate.qr_start_secret
    );
}

#[test]
fn test_sign() {}

#[test]
fn test_collect() {
    let json_str = r#"{"orderRef":"131daac9-16c6-4618-beb0-365768f37288","status":"pending","hintCode":"userMrtd"}"#;

    let collect: Collect = serde_json::from_str(json_str).unwrap();

    assert_eq!(Status::Pending, collect.status);
    assert_eq!(Some(HintCode::UserMRTD), collect.hint_code);
}

#[test]
fn test_collect_unknown_hint_code() {
    let json_str = r#"{"orderRef":"131daac9-16c6-4618-beb0-365768f37288","status":"failed","hintCode":"someFutureHintCode"}"#;

    let collect: Collect = serde_json::from_str(json_str).unwrap();

    assert_eq!(Status::Failed, collect.status);
    assert_eq!(Some(HintCode::Unknown), collect.hint_code);
}

#[test]
fn test_collect_complete() {
    let json_str = r#"{"orderRef":"131daac9-16c6-4618-beb0-365768f37288","status":"complete","completionData":{"user":{"personalNumber":"190000000000","name":"Karl Karlsson","givenName":"Karl","surname":"Karlsson"},"device":{"ipAddress":"192.168.0.1","uhi":"OZvYM9VvyiAmG7NA5jU5zqGcVpo="},"stepUp":{"mrtd":true},"bankIdIssueDate":"2020-02-01Z","signature":"<base64-encoded data>","ocspResponse":"<base64-encoded data>","risk":"low"}}"#;

    let completion_data = serde_json::from_str::<Collect>(json_str)
        .unwrap()
        .completion_data
        .unwrap();

    assert_eq!(Some(StepUp { mrtd: true, face: false }), completion_data.step_up);
    assert_eq!(Some(Risk::Low), completion_data.risk);
    assert_eq!("190000000000", completion_data.user.personal_number);
}

#[test]
fn test_authenticate_payload() {
    let payload = AuthenticatePayloadBuilder::default()
        .end_user_ip("192.168.1.2".to_string())
        .return_risk(true)
        .return_url("https://bankid.example/auth#nonce=a3618c72".to_string())
        .app(
            AppBuilder::default()
                .app_identifier("com.example".to_string())
                .device_os("IOS 16.7.7".to_string())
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

    assert_eq!(
        serde_json::json!({
            "endUserIp": "192.168.1.2",
            "requirement": {"stepUp": ["mrtd", "face"]},
            "returnRisk": true,
            "returnUrl": "https://bankid.example/auth#nonce=a3618c72",
            "app": {"appIdentifier": "com.example", "deviceOS": "IOS 16.7.7"}
        }),
        serde_json::to_value(payload).unwrap()
    );
}

#[test]
fn test_phone_payloads() {
    let auth = PhoneAuthenticatePayloadBuilder::default()
        .personal_number("200001012384".to_string())
        .call_initiator(CallInitiator::RP)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::json!({"personalNumber": "200001012384", "callInitiator": "RP"}),
        serde_json::to_value(auth).unwrap()
    );

    let sign = PhoneSignPayloadBuilder::default()
        .personal_number("200001012384".to_string())
        .call_initiator(CallInitiator::User)
        .user_visible_data("SGVsbG8=".to_string())
        .user_visible_data_format(UserVisibleDataFormat::Plaintext)
        .build()
        .unwrap();

    assert_eq!(
        serde_json::json!({
            "personalNumber": "200001012384",
            "callInitiator": "user",
            "userVisibleData": "SGVsbG8=",
            "userVisibleDataFormat": "plaintext"
        }),
        serde_json::to_value(sign).unwrap()
    );

    let response: PhoneAuthenticate = serde_json::from_str(r#"{"orderRef":"131daac9"}"#).unwrap();
    assert_eq!("131daac9", response.order_ref);
}

#[test]
fn test_cancel() {}
