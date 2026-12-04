// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
use super::{capture, folder, restore};
use mailcraft_model::{Account, AccountKind, FolderKind, Mailbox, Message};
use serde_json::Value;

fn account(mb: &mut Mailbox, email: &str) -> u64 {
    mb.add_account(Account { kind: AccountKind::Jmap, email: email.into(), ..Default::default() })
}

#[test]
fn only_local_drafts_of_the_selected_account_lie_in_its_copy() {
    let mut mb = Mailbox::default();
    let owner = account(&mut mb, "harbor@example.org");
    account(&mut mb, "hill@example.org");
    let target = folder(&mb, "HARBOR@example.org").unwrap();
    let other = folder(&mb, "hill@example.org").unwrap();
    let inbox = mb.folder_of_kind(owner, FolderKind::Inbox).unwrap();
    for (where_, subject) in [(target, "Lantern"), (other, "Hill"), (inbox, "Incoming")] {
        mb.add_message(Message {
            folder: where_,
            subject: subject.into(),
            message_id: format!("{subject}@example.org"),
            draft: where_ != inbox,
            ..Default::default()
        })
        .unwrap();
    }
    let saved = capture(&mb, target).unwrap();
    assert!(saved.contains("Lantern"));
    assert!(!saved.contains("Hill") && !saved.contains("Incoming"));
    let mut fresh = Mailbox::default();
    account(&mut fresh, "harbor@example.org");
    let here = folder(&fresh, "harbor@example.org").unwrap();
    restore(&mut fresh, here, &saved).unwrap();
    let draft = fresh.messages_in(here).next().unwrap();
    assert!(draft.draft);
    assert_eq!(draft.message_id, "Lantern@example.org");
    assert_eq!(draft.subject, "Lantern");
}

#[test]
fn a_bad_row_never_restores_a_partial_batch_or_puts_mail_in_the_outbox() {
    let mut mailbox = Mailbox::default();
    account(&mut mailbox, "harbor@example.org");
    let dest = folder(&mailbox, "harbor@example.org").unwrap();
    let draft = Message { message_id: "a@example.org".into(), draft: true, ..Default::default() };
    let mut rows: Vec<Value> = vec![serde_json::to_value(draft).unwrap(), serde_json::json!({"draft":false})];
    assert!(restore(&mut mailbox, dest, &serde_json::to_string(&rows).unwrap()).is_err());
    assert_eq!(mailbox.messages_in(dest).count(), 0);
    rows.truncate(1);
    rows[0]["sending"] = true.into();
    rows[0]["folder"] = 999.into();
    restore(&mut mailbox, dest, &serde_json::to_string(&rows).unwrap()).unwrap();
    assert!(!mailbox.messages_in(dest).next().unwrap().sending);
}
