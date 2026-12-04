//! Batch date reminders from metadata while the vault is open.
use crate::{
    expiry,
    model::{Document, Scope, ENVS},
    rotation,
    vault::R,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub days: u16,
    pub environments: Vec<String>,
    pub language: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: false,
            days: 30,
            environments: vec!["Production".into()],
            language: "en".into(),
        }
    }
}
impl Settings {
    pub fn validate(&self) -> R<()> {
        if !(1..=90).contains(&self.days)
            || self.environments.is_empty()
            || self
                .environments
                .iter()
                .any(|env| !ENVS.contains(&env.as_str()))
            || self.environments.iter().collect::<BTreeSet<_>>().len() != self.environments.len()
            || !["ja", "en", "zh"].contains(&self.language.as_str())
        {
            return Err("reminder-settings".into());
        }
        Ok(())
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Receipt {
    date: String,
    overdue: bool,
}

#[derive(Default)]
pub struct Batch {
    pub expiry: usize,
    pub rotation: usize,
    receipts: BTreeMap<String, Receipt>,
}
impl Batch {
    pub fn is_empty(&self) -> bool {
        self.receipts.is_empty()
    }
    pub fn record(&self, d: &mut Document) {
        d.reminder_receipts.extend(self.receipts.clone());
    }
    pub fn body(&self, language: &str) -> String {
        match language {
            "ja" => format!("有効期限の確認 {}件・更新予定の確認 {}件。「期限の一覧」を開いて確認してください。", self.expiry, self.rotation),
            "zh" => format!("到期检查 {} 项，轮换检查 {} 项。请打开到期总览查看。", self.expiry, self.rotation),
            _ => format!("Expiry reminders: {}. Rotation reminders: {}. Open Expiry overview for details.", self.expiry, self.rotation),
        }
    }
}

pub fn test_body(language: &str) -> &'static str {
    match language {
        "ja" => "ReleaseVaultのテスト通知です。",
        "zh" => "这是 ReleaseVault 的测试通知。",
        _ => "This is a ReleaseVault test notification.",
    }
}

pub fn collect(d: &Document, scope: &Scope, today: NaiveDate) -> Batch {
    let mut batch = Batch::default();
    let settings = &d.reminders;
    if !settings.enabled || settings.validate().is_err() {
        return batch;
    }
    let eligible = |env: &str| settings.environments.iter().any(|item| item == env);
    let receipt = |kind: &str, owner: u64, env: &str, field: &str, date: String, days: i64| {
        if days > i64::from(settings.days) {
            return None;
        }
        let key = format!("{kind}/{owner}/{env}/{field}");
        let overdue = days < 0;
        if d.reminder_receipts
            .get(&key)
            .is_some_and(|saved| saved.date == date && (saved.overdue || !overdue))
        {
            return None;
        }
        Some((key, Receipt { date, overdue }))
    };
    for item in expiry::overview(d, scope, today).items {
        if !eligible(&item.scope.env) {
            continue;
        }
        if let Some((key, value)) = item.days.and_then(|days| {
            receipt(
                "expiry",
                item.source_id,
                &item.scope.env,
                &item.def.key,
                item.expires,
                days,
            )
        }) {
            batch.expiry += 1;
            batch.receipts.insert(key, value);
        }
    }
    for item in rotation::schedule(d, scope, today) {
        if !eligible(&item.scope.env) {
            continue;
        }
        if let Some((key, value)) = receipt(
            "rotation",
            item.source_id,
            &item.scope.env,
            &item.def.key,
            item.next,
            item.days,
        ) {
            batch.rotation += 1;
            batch.receipts.insert(key, value);
        }
    }
    batch
}
