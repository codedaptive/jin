//! Item 23: for a check marked `signed`, `tn proven` exits 6 on a receipt with no signature, a wrong one, or one
//! signed by a key that is only in the commit being judged. `tn status` still calls the check proven on an unsigned
//! receipt and says it is unsigned.
use std::fs;
use std::path::Path;

use crate::support::{git, minisign_sign, new_repo, only_receipt_id, run_case, tn, write_file, Checks, MinisignKey, World};

/// `covers` leaves validation/tensile.pub out, so adding a key to it never makes the receipt stale: every exit 6
/// below is about the signature, not the code.
const CHECK_FILE: &str =
    "[[check]]\nid = \"demo\"\nrun = \"cargo test\"\ncovers = [\"src/\", \"Cargo.toml\"]\nsigned = true\n";

const LIB: &str = "#[test]\nfn t_one() {\n    assert_eq!(1 + 1, 2);\n}\n";

const PUB: &str = "validation/tensile.pub";

#[test]
#[ignore = "acceptance: make accept"]
fn item_23_a_signed_check_counts_only_a_trusted_signature() {
    run_case(23, |w, c| {
        let k1 = MinisignKey::new([1; 32], [0x11; 8]);
        let k2 = MinisignKey::new([2; 32], [0x22; 8]);
        let k3 = MinisignKey::new([3; 32], [0x33; 8]);
        let files = [("tensile.toml", CHECK_FILE), ("src/lib.rs", LIB), (PUB, k1.public_file.as_str())];
        let repo = new_repo(w, "twentythree", &files);
        let ran = tn(w, &repo, &["run"]);
        c.check(ran.code == Some(0), &format!("tn run exits 0 (proven), saw {}", ran.shown()));
        commit(w, &repo, "unsigned receipt");
        let proven = tn(w, &repo, &["proven", "HEAD"]);
        c.check(proven.code == Some(6), &format!("tn proven HEAD with no signature exits 6, saw {}", proven.shown()));
        let status = tn(w, &repo, &["status"]);
        let said = status.stdout.split_whitespace().any(|word| word == "proven") && status.stdout.contains("unsigned");
        let want = "tn status on the unsigned receipt exits 0 and says proven and unsigned";
        c.check(status.code == Some(0) && said, &format!("{want}, saw {}", status.shown()));

        let id = only_receipt_id(&repo, "demo");
        if id.is_empty() {
            return c.check(false, "one receipt in validation/tensile/demo/ to sign, saw none or several");
        }
        let receipt = fs::read(repo.join(format!("validation/tensile/demo/{id}.json"))).unwrap_or_default();
        signed(c, w, &repo, &id, &minisign_sign(&k3, &receipt, "tn accept"), (6, "signed by K3, not in tensile.pub"));
        let other = [receipt.as_slice(), b"\n"].concat();
        signed(c, w, &repo, &id, &minisign_sign(&k1, &other, "tn accept"), (6, "signed by K1 over other bytes"));

        git(w, &repo, &["checkout", "-q", "-b", "new-key"]);
        write_file(&repo, PUB, &trusted_keys(&[&k1, &k2]));
        let by_k2 = minisign_sign(&k2, &receipt, "tn accept");
        signed(c, w, &repo, &id, &by_k2, (6, "signed by K2, a key only in the judged commit"));
        git(w, &repo, &["checkout", "-q", "main"]);

        let by_k1 = minisign_sign(&k1, &receipt, "tn accept");
        signed(c, w, &repo, &id, &by_k1, (0, "on main, signed by K1, a key in main's tensile.pub"));
    });
}

/// Writes `signature` beside receipt `id` as `<id>.json.minisig` (spec s7), commits, and checks that
/// `tn proven HEAD` exits `want.0`.
fn signed(c: &mut Checks, w: &World, repo: &Path, id: &str, signature: &str, want: (i32, &str)) {
    write_file(repo, &format!("validation/tensile/demo/{id}.json.minisig"), signature);
    commit(w, repo, want.1);
    let proven = tn(w, repo, &["proven", "HEAD"]);
    let (code, what) = want;
    c.check(proven.code == Some(code), &format!("tn proven HEAD, {what}: exit {code}, saw {}", proven.shown()));
}

/// The key file for several keys: their two-line minisign public key blocks one after another. The spec names the
/// file and its format but not how several keys sit in it; this concatenation is the form assumed here.
fn trusted_keys(keys: &[&MinisignKey]) -> String {
    keys.iter().map(|key| key.public_file.as_str()).collect()
}

fn commit(w: &World, repo: &Path, message: &str) {
    git(w, repo, &["add", "-A"]);
    // Empty allowed: a tn that wrote nothing still leaves a commit the next step can ask about.
    git(w, repo, &["commit", "-q", "--allow-empty", "-m", message]);
}
