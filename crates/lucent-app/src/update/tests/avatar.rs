use super::*;

#[test]
fn avatar_channel_verifies_the_fork_key_and_rejects_tampering() {
    assert_eq!(updater::FEED, "https://github.com/uvetal555-ux/Lucent-Obsidian/releases/latest/download/latest.json");
    let mut sample = include_bytes!("../../../../../fork.pub").to_vec();
    let signature = include_str!("../../../../../fork-check.sig");
    verify_signature(&sample, signature).expect("fork's signed fixture");
    sample[0] ^= 1;
    assert!(verify_signature(&sample, signature).is_err());
}
