// SPDX-FileCopyrightText: MailCraft contributors
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Account-scoped draft storage provided by the WebOS parent. The standalone app uses its own storage.

use js_sys::{Function, Reflect};
use mailcraft_ui_egui::MailApp;
use wasm_bindgen::{JsCast, JsValue};

pub struct DraftHost {
    owner: String,
    initial: Option<String>,
    last: Option<String>,
    revision: Option<u64>,
    object: JsValue,
    save: Function,
    failed: Function,
    enabled: bool,
}

impl DraftHost {
    pub fn read() -> Option<Self> {
        let window = web_sys::window()?;
        let object = Reflect::get(&window, &"mailcraftWebosDrafts".into()).ok().filter(JsValue::is_object)?;
        let owner = Reflect::get(&object, &"address".into()).ok()?.as_string()?;
        let initial = Reflect::get(&object, &"initial".into()).ok()?.as_string()?;
        let save = Reflect::get(&object, &"save".into()).ok()?.dyn_into().ok()?;
        let failed = Reflect::get(&object, &"failed".into()).ok()?.dyn_into().ok()?;
        Some(Self { owner, initial: Some(initial), last: None, revision: None, object, save, failed, enabled: true })
    }

    pub fn poll(&mut self, app: &mut MailApp) {
        if !self.enabled || self.revision == Some(app.session.rev()) {
            return;
        }
        let Some(folder) = crate::workspace_drafts::folder(&app.session.mailbox, &self.owner) else { return };
        if let Err(message) = self.observe(app, folder) {
            self.enabled = false;
            let _ = self.failed.call1(&self.object, &message.clone().into());
            app.status(message);
        }
    }

    fn observe(&mut self, app: &mut MailApp, folder: mailcraft_model::Id) -> Result<(), String> {
        let starting = self.initial.take();
        if let Some(text) = &starting {
            crate::workspace_drafts::restore(&mut app.session.mailbox, folder, text)?;
        }
        let data = crate::workspace_drafts::capture(&app.session.mailbox, folder)?;
        if starting.is_none() && self.last.as_ref() != Some(&data) {
            self.save.call1(&self.object, &JsValue::from_str(&data)).map_err(|_| "The WebOS account could not accept the drafts.".to_string())?;
        }
        self.last = Some(data);
        self.revision = Some(app.session.rev());
        Ok(())
    }
}
