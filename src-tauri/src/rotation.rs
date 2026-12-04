//! Rotation dates belong to the credential slot and survive a value replacement.
use crate::{
    model::{Def, Document, Scope, ENVS},
    vault::R,
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Plan {
    pub next: String,
    pub rotated: String,
    pub reviewed: String,
    pub contact: String,
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Guide {
    PlayUpload,
    AppleApi,
    AppleCertificate,
}

impl Guide {
    pub fn for_def(def: &Def) -> Option<Self> {
        if def.guide == "custom" {
            return None;
        }
        match def.key.as_str() {
            "PLAY_UPLOAD_KEYSTORE"
            | "PLAY_UPLOAD_KEY_ALIAS"
            | "PLAY_UPLOAD_KEYSTORE_PASSWORD"
            | "PLAY_UPLOAD_KEY_PASSWORD"
            | "PLAY_UPLOAD_SHA256" => Some(Self::PlayUpload),
            "APPLE_API_KEY" | "APPLE_API_ISSUER" | "APPLE_API_KEY_P8" => Some(Self::AppleApi),
            "APPLE_CERTIFICATE"
            | "APPLE_CERTIFICATE_PASSWORD"
            | "APPLE_SIGNING_IDENTITY"
            | "APPLE_STORE_CERTIFICATE"
            | "APPLE_STORE_CERTIFICATE_PASSWORD"
            | "APPLE_INSTALLER_CERTIFICATE"
            | "APPLE_INSTALLER_PASSWORD"
            | "APPLE_INSTALLER_IDENTITY"
            | "APPLE_PROVISIONING_PROFILE" => Some(Self::AppleCertificate),
            _ => None,
        }
    }

    pub fn url(self, portal: bool) -> &'static str {
        match (self, portal) {
            (Self::PlayUpload, false) => "https://support.google.com/googleplay/android-developer/answer/9842756#reset",
            (Self::PlayUpload, true) => "https://play.google.com/console/",
            (Self::AppleApi, false) => "https://developer.apple.com/help/app-store-connect/get-started/app-store-connect-api/",
            (Self::AppleApi, true) => "https://appstoreconnect.apple.com/access/integrations/api",
            (Self::AppleCertificate, false) => "https://developer.apple.com/help/account/reference/revoking-privileges/",
            (Self::AppleCertificate, true) => "https://developer.apple.com/account/resources/certificates/list",
        }
    }
}

fn date(value: &str) -> R<Option<NaiveDate>> {
    if value.is_empty() {
        return Ok(None);
    }
    let parsed = NaiveDate::parse_from_str(value, "%Y-%m-%d").map_err(|_| "date")?;
    if value.len() != 10 || parsed.to_string() != value {
        return Err("date".into());
    }
    Ok(Some(parsed))
}

impl Document {
    pub fn rotation_plan(&self, scope: &Scope, field: &str) -> Option<&Plan> {
        let owner = self
            .local_entry(scope, field)
            .ok()
            .and_then(|entry| entry.owner);
        let owner_scope = Scope {
            project: owner.unwrap_or(scope.project),
            ..scope.clone()
        };
        self.rotations.get(&Self::address(&owner_scope, field))
    }

    pub fn set_rotation_plan(
        &mut self,
        scope: &Scope,
        field: &str,
        mut plan: Plan,
        today: NaiveDate,
    ) -> R<()> {
        self.def(scope, field)?;
        self.require_owner(scope, field)?;
        let next = date(&plan.next)?;
        let rotated = date(&plan.rotated)?;
        let reviewed = date(&plan.reviewed)?;
        if rotated.is_some_and(|value| value > today) || reviewed.is_some_and(|value| value > today)
        {
            return Err("rotation-future".into());
        }
        plan.contact = plan.contact.trim().into();
        if plan.contact.chars().count() > 120 || plan.contact.chars().any(char::is_control) {
            return Err("invalid".into());
        }
        let address = Self::address(scope, field);
        if next.is_none() && rotated.is_none() && reviewed.is_none() && plan.contact.is_empty() {
            self.rotations.remove(&address);
        } else {
            self.rotations.insert(address, plan);
        }
        self.event(scope, field, "rotation");
        Ok(())
    }
}

#[derive(Serialize)]
pub struct Scheduled {
    pub scope: Scope,
    pub def: Def,
    pub source: String,
    pub source_id: u64,
    pub projects: Vec<u64>,
    pub next: String,
    pub days: i64,
    pub expires: Option<String>,
}

pub fn schedule(d: &Document, current: &Scope, today: NaiveDate) -> Vec<Scheduled> {
    let mut items = BTreeMap::new();
    if d.rotations.is_empty() {
        return Vec::new();
    }
    for project in &d.projects {
        for env in ENVS {
            let mut seen = BTreeSet::new();
            let mut targets: Vec<_> = project.targets.iter().collect();
            // Prefer the visible sheet for the current project.
            targets.sort_by_key(|target| {
                !(project.id == current.project && target.as_str() == current.target)
            });
            for target in targets {
                let scope = Scope {
                    project: project.id,
                    target: target.clone(),
                    env: env.into(),
                };
                for def in d.defs(&scope).unwrap_or_default() {
                    if !seen.insert(&def.key) {
                        continue;
                    }
                    let Some(plan) = d.rotation_plan(&scope, &def.key) else {
                        continue;
                    };
                    let Ok(Some(next)) = date(&plan.next) else {
                        continue;
                    };
                    let owner = d
                        .local_entry(&scope, &def.key)
                        .ok()
                        .and_then(|entry| entry.owner)
                        .unwrap_or(project.id);
                    let row = items
                        .entry((owner, env, &def.key))
                        .or_insert_with(|| Scheduled {
                            scope: scope.clone(),
                            def: def.clone(),
                            source: d
                                .projects
                                .iter()
                                .find(|item| item.id == owner)
                                .map(|item| item.name.clone())
                                .unwrap_or_else(|| owner.to_string()),
                            source_id: owner,
                            projects: Vec::new(),
                            next: plan.next.clone(),
                            days: (next - today).num_days(),
                            expires: d
                                .entry(&scope, &def.key)
                                .ok()
                                .and_then(|entry| date(&entry.expires).ok().flatten())
                                .map(|date| date.to_string()),
                        });
                    if owner == project.id {
                        row.scope = scope.clone();
                        row.def = def.clone();
                    }
                    row.projects.push(project.id);
                }
            }
        }
    }
    let mut rows: Vec<_> = items.into_values().collect();
    rows.sort_by_key(|item| item.days);
    rows
}
