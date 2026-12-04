// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Only locally composed drafts of the mailbox supplied by the embedding workspace.
//! JMAP owns the server's messages. Browser preferences and other accounts stay out of this file.

use mailcraft_model::{AccountKind, FolderKind, Id, Mailbox, Message};

pub fn folder(mailbox: &Mailbox, email: &str) -> Option<Id> {
    let owner = mailbox.accounts.iter().find(|a| a.kind == AccountKind::Jmap && a.email.eq_ignore_ascii_case(email))?;
    mailbox.folder_of_kind(owner.id, FolderKind::Drafts)
}

pub fn capture(mailbox: &Mailbox, folder: Id) -> Result<String, String> {
    let items: Vec<_> = mailbox.messages_in(folder).filter(|m| m.draft && m.server.is_none()).collect();
    serde_json::to_string(&items).map_err(|e| e.to_string())
}

pub fn restore(mailbox: &mut Mailbox, folder: Id, text: &str) -> Result<(), String> {
    // Use the browser mailbox reader's item and parsed-memory limits, as well as the
    // workspace's file-size limit, before installing any object into the live mailbox.
    if text.len() > 128 << 20 {
        return Err("The saved drafts exceed the workspace file size limit.".into());
    }
    let budget = mailcraft_model::load_limit::Budget::new(250_000, 1 << 30);
    let drafts: Vec<Message> =
        mailcraft_model::load_limit::read_json(text.as_bytes(), &budget).map_err(|_| "The saved drafts could not be read.".to_string())?;
    let mut next = mailbox.clone();
    for mut draft in drafts {
        if !draft.draft || draft.server.is_some() || draft.unfetched || draft.message_id.is_empty() {
            return Err("The saved drafts contain an invalid draft.".into());
        }
        // Local numeric ids belong to the old session. The Message-ID survives every edit.
        draft.id = 0;
        draft.folder = folder;
        draft.sending = false;
        draft.send_at = None;
        draft.held.clear();
        next.add_message(draft).map_err(|e| e.to_string())?;
    }
    *mailbox = next;
    Ok(())
}

#[cfg(test)]
#[path = "workspace_drafts_tests.rs"]
mod tests;
