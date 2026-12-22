use super::*;

#[test]
fn the_last_paragraph_decides_whether_a_reply_asks() {
    assert!(last_paragraph_asks(
        "I looked at both.\n\nWhich one do you want?"
    ));
    assert!(last_paragraph_asks("Which one do you want?  \n\n"));
    assert!(last_paragraph_asks("**Shall I push it?**"));
    // The user's "no click steps" reply.
    assert!(!last_paragraph_asks(
        "The fix is in. There are no click steps for you: it works now."
    ));
    // A "?" only inside a code block.
    assert!(!last_paragraph_asks(
        "Run this:\n\n```bash\nls *.txt?\n```\n"
    ));
    // A question mid-reply, then a statement.
    assert!(!last_paragraph_asks(
        "Do you want the old one? I kept it.\n\nIt is in the backup folder."
    ));
    assert!(!last_paragraph_asks(""));
}
