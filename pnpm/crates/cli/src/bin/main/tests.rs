#[test]
fn freed_memory_is_purged_within_milliseconds() {
    let purge_delay = pnpm_ffi_mimalloc::purge_delay();
    assert!((0..=10).contains(&purge_delay), "purge delay: {purge_delay} ms");
}
