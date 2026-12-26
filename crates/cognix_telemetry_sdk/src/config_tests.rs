use super::*;

#[test]
fn validate_accepts_default_config() {
    let config = TelemetrySdkConfig::new("https://platform.khulnasoft.com/telemetry/v1/batch", "k");
    assert!(config.validate().is_ok());
}

#[test]
fn validate_rejects_empty_endpoint_or_write_key() {
    let empty_endpoint = TelemetrySdkConfig::new("   ", "key");
    assert!(matches!(
        empty_endpoint.validate(),
        Err(TelemetryError::InvalidConfig(_))
    ));

    let empty_key =
        TelemetrySdkConfig::new("https://platform.khulnasoft.com/telemetry/v1/batch", "");
    assert!(matches!(
        empty_key.validate(),
        Err(TelemetryError::InvalidConfig(_))
    ));
}

#[test]
fn validate_rejects_zero_batch_limits() {
    let mut zero_events =
        TelemetrySdkConfig::new("https://platform.khulnasoft.com/telemetry/v1/batch", "key");
    zero_events.max_batch_events = 0;
    assert!(matches!(
        zero_events.validate(),
        Err(TelemetryError::InvalidConfig(_))
    ));

    let mut zero_bytes =
        TelemetrySdkConfig::new("https://platform.khulnasoft.com/telemetry/v1/batch", "key");
    zero_bytes.max_batch_bytes = 0;
    assert!(matches!(
        zero_bytes.validate(),
        Err(TelemetryError::InvalidConfig(_))
    ));
}

#[test]
fn telemetry_auth_helpers_set_bearer_token() {
    assert_eq!(TelemetryAuth::anonymous().bearer_token, None);
    assert_eq!(
        TelemetryAuth::bearer("tok_123").bearer_token.as_deref(),
        Some("tok_123")
    );
}
