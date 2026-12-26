use super::*;

#[test]
fn next_delay_grows_exponentially_and_caps() {
    let policy = RetryPolicy {
        max_retries: 4,
        initial_backoff: Duration::from_secs(2),
        max_backoff: Duration::from_secs(10),
    };

    assert_eq!(policy.next_delay(0, None), Some(Duration::from_secs(2)));
    assert_eq!(policy.next_delay(1, None), Some(Duration::from_secs(4)));
    assert_eq!(policy.next_delay(2, None), Some(Duration::from_secs(8)));
    assert_eq!(policy.next_delay(3, None), Some(Duration::from_secs(10)));
    assert_eq!(policy.next_delay(4, None), None);
}

#[test]
fn next_delay_honors_retry_after_capped_by_max_backoff() {
    let policy = RetryPolicy {
        max_retries: 2,
        initial_backoff: Duration::from_secs(1),
        max_backoff: Duration::from_secs(15),
    };

    assert_eq!(
        policy.next_delay(0, Some(Duration::from_secs(6))),
        Some(Duration::from_secs(6))
    );
    assert_eq!(
        policy.next_delay(0, Some(Duration::from_secs(60))),
        Some(Duration::from_secs(15))
    );
}
