//! One bounded recovery attempt for a temporarily refused asset, not a bypass.
pub(crate) fn retry_policy(status: u16, failures: u32) -> (bool, u64) {
    if status == 404 || (status == 403 && failures > 1) {
        (true, 600)
    } else {
        (false, 2_u64.pow(failures.min(6)))
    }
}

#[cfg(test)]
mod tests {
    use super::retry_policy;
    #[test]
    fn a_refused_texture_gets_one_short_retry_then_the_normal_cooldown() {
        assert_eq!(retry_policy(403, 1), (false, 2));
        for failures in 2..=20 {
            assert_eq!(retry_policy(403, failures), (true, 600));
        }
    }
    #[test]
    fn missing_assets_and_temporary_network_failures_keep_their_limits() {
        assert_eq!(retry_policy(404, 1), (true, 600));
        assert_eq!(retry_policy(503, 1), (false, 2));
        assert_eq!(retry_policy(0, 3), (false, 8));
        assert_eq!(retry_policy(500, 99), (false, 64));
    }
}
