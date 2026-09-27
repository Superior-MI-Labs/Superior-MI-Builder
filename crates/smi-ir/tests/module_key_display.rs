use smi_ir::{ModuleId, ModuleKey, SemanticVersion, Sha256Digest, VersionedRef};

fn module_key(hex_digit: char) -> ModuleKey {
    let module = VersionedRef::new(
        ModuleId::new("example.echo").expect("valid module id"),
        SemanticVersion::new(1, 2, 3),
    );
    let digest = Sha256Digest::new(hex_digit.to_string().repeat(64)).expect("valid digest");
    ModuleKey::new(module, digest)
}

#[test]
fn module_key_display_preserves_exact_identity() {
    let key = module_key('0');
    assert_eq!(
        key.to_string(),
        format!("example.echo@1.2.3#{}", "0".repeat(64))
    );
}

#[test]
fn module_key_display_distinguishes_manifest_revisions() {
    let first = module_key('0').to_string();
    let second = module_key('1').to_string();

    assert_ne!(first, second);
    assert!(first.starts_with("example.echo@1.2.3#"));
    assert!(second.starts_with("example.echo@1.2.3#"));
}
