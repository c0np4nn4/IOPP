use crate::field::FE;
use crate::fs::FS;

#[test]
fn test_fs_deterministic() {
    let mut fs1 = FS::new();
    let mut fs2 = FS::new();

    fs1.absorb(FE::new(42));
    fs2.absorb(FE::new(42));

    // 같은 값을 넣으면 같은 난수가 나와야 합니다.
    assert_eq!(fs1.squeeze().value(), fs2.squeeze().value());
}

#[test]
fn test_fs_fiat_shamir_security() {
    let mut fs1 = FS::new();
    let mut fs2 = FS::new();

    fs1.absorb(FE::new(100));
    fs2.absorb(FE::new(99));

    // 다른 값을 넣으면 완전히 다른 난수가 나와야 합니다.
    assert_ne!(fs1.squeeze().value(), fs2.squeeze().value());
}

#[test]
fn test_consecutive_squeezes() {
    let mut fs = FS::new();
    fs.absorb(FE::new(42));

    let challenge1 = fs.squeeze();
    let challenge2 = fs.squeeze();

    // 연속으로 호출하면 매번 다른 난수가 나와야 합니다.
    assert_ne!(challenge1.value(), challenge2.value());
}
