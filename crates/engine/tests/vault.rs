//! The system's own safe storage. Needs one that is unlocked, so it only runs when asked:
//! cargo test -p foldwing-engine --test vault -- --ignored
use foldwing_engine::vault::{System, Vault};

#[test]
#[ignore]
fn keeps_and_forgets() {
    let (k, long) = ("foldwing-test", "kalima-".repeat(900));
    System.set(k, "one").unwrap();
    assert_eq!(System.get(k).unwrap().as_deref(), Some("one"));
    // Microsoft's sign-ins are longer than what Windows takes in one piece.
    System.set(k, &long).unwrap();
    assert_eq!(System.get(k).unwrap(), Some(long));
    System.set(k, "two").unwrap();
    assert_eq!(System.get(k).unwrap().as_deref(), Some("two"));
    System.remove(k);
    assert_eq!(System.get(k).unwrap(), None);
}
