use crate::vault::{self, Key, R};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Clone, Serialize, Deserialize)]
pub struct Def {
    pub key: String,
    pub name: String,
    pub kind: String,
    pub group: String,
    pub guide: String,
    pub targets: Vec<String>,
}
pub fn catalog() -> &'static Vec<Def> {
    static C: std::sync::OnceLock<Vec<Def>> = std::sync::OnceLock::new();
    C.get_or_init(|| serde_json::from_str(include_str!("../../resources/catalog.json")).unwrap())
}
pub const ENVS: [&str; 3] = ["Development", "Staging", "Production"];
#[derive(Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: u64,
    pub name: String,
    pub targets: Vec<String>,
    pub custom: Vec<Def>,
    #[serde(default)]
    pub development_directory: String,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub readiness: BTreeMap<String, crate::readiness::Policy>,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct ActionsMapping {
    pub name: String,
    pub repo: String,
    pub environment: String,
    pub workflow: String,
    pub job: String,
}
impl ActionsMapping {
    pub fn matches_destination(&self, repo: &str, env: &str) -> bool {
        self.repo.eq_ignore_ascii_case(repo) && self.environment.eq_ignore_ascii_case(env)
    }
}
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Binding {
    #[serde(default)]
    pub app: Option<crate::github_app::RemoteId>,
    pub repo: String,
    pub environment: String,
    #[serde(default)]
    pub name: String,
    pub polled: String,
    pub remote: String,
    pub automatic: bool,
}
#[derive(Default, Clone, Serialize, Deserialize)]
pub struct Entry {
    #[serde(default)]
    pub owner: Option<u64>,
    #[serde(default)]
    pub matched_fingerprint: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub app_password_label: String,
    #[serde(default)]
    pub apple_check: Option<crate::apple_api::Evidence>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_id_prefix: Option<crate::apple_ids::AppIdPrefix>,
    #[serde(default)]
    pub binding: Option<Binding>,
    #[serde(with = "vault::blob")]
    pub cipher: Vec<u8>,
    pub expires: String,
    pub synced: String,
    pub evidence: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Event {
    pub at: String,
    pub action: String,
    pub project: u64,
    pub env: String,
    pub key: String,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Document {
    #[serde(default)]
    pub external_locations: BTreeMap<String, (String, String)>,
    #[serde(default)]
    pub reminders: crate::reminders::Settings,
    #[serde(default)]
    pub reminder_receipts: BTreeMap<String, crate::reminders::Receipt>,
    #[serde(default)]
    pub rotations: BTreeMap<String, crate::rotation::Plan>,
    #[serde(default)]
    pub actions_mappings: BTreeMap<String, ActionsMapping>,
    #[serde(default)]
    pub apple_reports: BTreeMap<String, crate::apple_api::Report>,
    #[serde(default)]
    pub workflow_previews: BTreeMap<String, crate::workflow_pr::Preview>,
    #[serde(default)]
    pub release_drafts: BTreeMap<String, crate::publishing::ReleaseDraft>,
    #[serde(default)]
    pub action_reports: BTreeMap<u64, crate::actions::Report>,
    #[serde(default)]
    pub github_apps: BTreeMap<u64, crate::github_app::Connection>,
    pub projects: Vec<Project>,
    pub entries: BTreeMap<String, Entry>,
    pub audit: Vec<Event>,
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Scope {
    pub project: u64,
    pub target: String,
    pub env: String,
}
impl Default for Scope {
    fn default() -> Self {
        Self {
            project: 1,
            target: "mac-direct".into(),
            env: "Production".into(),
        }
    }
}
impl Document {
    pub fn initial() -> Self {
        Self {
            projects: vec![Project {
                id: 1,
                name: "ReleaseVault".into(),
                targets: vec!["mac-direct".into(), "mac-store".into()],
                custom: vec![],
                development_directory: String::new(),
                readiness: BTreeMap::new(),
            }],
            github_apps: BTreeMap::new(),
            actions_mappings: BTreeMap::new(),
            rotations: BTreeMap::new(),
            external_locations: BTreeMap::new(),
            reminders: Default::default(),
            reminder_receipts: BTreeMap::new(),
            action_reports: BTreeMap::new(),
            release_drafts: BTreeMap::new(),
            workflow_previews: BTreeMap::new(),
            apple_reports: BTreeMap::new(),
            entries: BTreeMap::new(),
            audit: vec![],
        }
    }
    pub fn project(&self, s: &Scope) -> R<&Project> {
        self.projects
            .iter()
            .find(|p| {
                p.id == s.project && p.targets.contains(&s.target) && ENVS.contains(&s.env.as_str())
            })
            .ok_or_else(|| "scope".into())
    }
    pub fn defs(&self, s: &Scope) -> R<Vec<&Def>> {
        let p = self.project(s)?;
        Ok(catalog()
            .iter()
            .chain(&p.custom)
            .filter(|d| d.targets.contains(&s.target))
            .collect())
    }
    pub fn def(&self, s: &Scope, k: &str) -> R<&Def> {
        self.defs(s)?
            .into_iter()
            .find(|d| d.key == k)
            .ok_or_else(|| "key".into())
    }
    pub fn address(s: &Scope, k: &str) -> String {
        format!("{}/{}/{}", s.project, s.env, k)
    }
    pub fn actions_mapping(&self, s: &Scope, k: &str) -> Option<&ActionsMapping> {
        self.actions_mappings.get(&Self::address(s, k))
    }
    pub fn actions_name<'a>(&'a self, s: &Scope, k: &'a str, repo: &str, env: &str) -> R<&'a str> {
        let name = match self.actions_mapping(s, k) {
            Some(mapping) if mapping.matches_destination(repo, env) => &mapping.name,
            Some(_) => return Err("actions-mapping-target".into()),
            None => k,
        };
        if !key_ok(name) {
            return Err("reserved".into());
        }
        if self.actions_name_conflicts(s, k, name, repo, env)? {
            return Err("actions-mapping-duplicate".into());
        }
        Ok(name)
    }
    fn actions_name_conflicts(
        &self, s: &Scope, k: &str, name: &str, repo: &str, env: &str,
    ) -> R<bool> {
        let secret = self.def(s, k)?.kind == "secret";
        let prefix = Self::address(s, "");
        let project = self.project(s)?;
        let same_kind = |field: &str| {
            field != k && catalog().iter().chain(&project.custom).any(|def| {
                def.key == field && (def.kind == "secret") == secret
            })
        };
        for (other, saved) in self.actions_mappings.range(prefix.clone()..) {
            let Some(field) = other.strip_prefix(&prefix) else { break };
            if same_kind(field) && saved.name == name && saved.matches_destination(repo, env) {
                return Ok(true);
            }
        }
        // Older entries can have a confirmed GitHub binding without an explicit mapping.
        for (other, entry) in self.entries.range(prefix.clone()..) {
            let Some(field) = other.strip_prefix(&prefix) else { break };
            let Some(binding) = &entry.binding else { continue };
            let bound_name = if binding.name.is_empty() { field } else { &binding.name };
            if bound_name == name
                && binding.repo.eq_ignore_ascii_case(repo)
                && binding.environment.eq_ignore_ascii_case(env)
                && same_kind(field)
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
    pub fn set_actions_mapping(
        &mut self,
        s: &Scope,
        k: &str,
        mapping: Option<ActionsMapping>,
    ) -> R<()> {
        self.def(s, k)?;
        if matches!(k, "APPLE_ACCOUNT_PASSWORD" | "GITHUB_SSH_KEY_PATH") {
            return Err("vault-only".into());
        }
        let address = Self::address(s, k);
        if let Some(mapping) = mapping {
            crate::integrations::dest(&mapping.repo, &mapping.environment)?;
            if !key_ok(&mapping.name) {
                return Err("actions-mapping-name".into());
            }
            if [&mapping.workflow, &mapping.job]
                .iter()
                .any(|value| value.len() > 240 || value.chars().any(char::is_control))
            {
                return Err("invalid".into());
            }
            if self.actions_name_conflicts(s, k, &mapping.name, &mapping.repo, &mapping.environment)? {
                return Err("actions-mapping-duplicate".into());
            }
            self.actions_mappings.insert(address.clone(), mapping);
        } else {
            self.actions_mappings.remove(&address);
        }
        // Drop the old observation when its destination or remote name no longer matches.
        let obsolete = self.entries.get(&address).and_then(|entry| entry.binding.as_ref())
            .is_some_and(|binding| {
                let observed_name = if binding.name.is_empty() { k } else { &binding.name };
                self.actions_name(s, k, &binding.repo, &binding.environment) != Ok(observed_name)
            });
        if obsolete {
            if let Some(entry) = self.entries.get_mut(&address) {
                entry.binding = None;
                entry.synced.clear();
            }
        }
        self.workflow_previews.remove(&crate::publishing::ReleaseDraft::address(s));
        self.event(s, k, "actions-mapping");
        Ok(())
    }
    pub fn event(&mut self, s: &Scope, k: &str, action: &str) {
        self.audit.push(Event {
            at: chrono::Utc::now().to_rfc3339(),
            action: action.into(),
            project: s.project,
            env: s.env.clone(),
            key: k.into(),
        });
    }
    pub fn save(&mut self, s: &Scope, k: &str, b: &[u8], expires: &str, key: &Key) -> R<()> {
        self.def(s, k)?;
        self.require_owner(s, k)?;
        if [
            crate::integrations::PRIVATE,
            crate::integrations::PUBLIC,
            crate::integrations::PASS,
        ]
        .contains(&k)
            && self.entry(s, k).is_ok()
        {
            return Err("occupied".into());
        }
        if b.is_empty() || b.len() > 4 * 1024 * 1024 {
            return Err("size".into());
        }
        if !expires.is_empty() {
            chrono::NaiveDate::parse_from_str(expires, "%Y-%m-%d").map_err(|_| "date")?;
        }
        let app_id_prefix = if k == crate::apple_ids::APP_ID && self.def(s, k)?.guide == "apple-id"
        {
            self.entered_app_prefix(s, b, key)?
        } else {
            None
        };
        self.entries.insert(
            Self::address(s, k),
            Entry {
                app_id_prefix,
                cipher: vault::seal(key, b)?,
                expires: expires.into(),
                ..Default::default()
            },
        );
        self.invalidate_linked_metadata(s, k);
        self.event(s, k, "save");
        Ok(())
    }
    pub(crate) fn invalidate_linked_metadata(&mut self, s: &Scope, k: &str) {
        for project in self.dependents(s, k) {
            let linked = Scope {
                project,
                ..s.clone()
            };
            if let Some(e) = self.entries.get_mut(&Self::address(&linked, k)) {
                e.synced.clear();
                e.binding = None;
            }
            self.event(&linked, k, "source-changed");
        }
    }
    pub fn save_app_password(
        &mut self,
        s: &Scope,
        password: &[u8],
        label: &str,
        expires: &str,
        key: &Key,
    ) -> R<()> {
        const FIELD: &str = "APPLE_PASSWORD";
        if self.def(s, FIELD)?.guide != "apple-account"
            || label.chars().count() > 200
            || label.chars().any(char::is_control)
        {
            return Err("invalid".into());
        }
        self.require_owner(s, FIELD)?;
        if password.is_empty() {
            if !expires.is_empty() {
                chrono::NaiveDate::parse_from_str(expires, "%Y-%m-%d").map_err(|_| "date")?;
            }
            let entry = self
                .entries
                .get_mut(&Self::address(s, FIELD))
                .ok_or("missing")?;
            entry.expires = expires.into();
            self.event(s, FIELD, "save");
        } else {
            self.save(s, FIELD, password, expires, key)?;
        }
        self.entries
            .get_mut(&Self::address(s, FIELD))
            .ok_or("missing")?
            .app_password_label = label.trim().into();
        Ok(())
    }
    fn validate_project(name: &str, targets: &[String]) -> R<()> {
        if name.trim().is_empty()
            || name.len() > 120
            || targets.is_empty()
            || targets.len() > 20
            || targets
                .iter()
                .any(|t| !catalog().iter().any(|d| d.targets.contains(t)))
        {
            return Err("invalid".into());
        }
        Ok(())
    }
    pub fn edit_project(&mut self, id: u64, name: &str, targets: Vec<String>) -> R<()> {
        Self::validate_project(name, &targets)?;
        let p = self
            .projects
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or("scope")?;
        p.name = name.trim().into();
        p.targets = targets;
        Ok(())
    }
    pub fn add_project(&mut self, name: &str, targets: Vec<String>) -> R<u64> {
        Self::validate_project(name, &targets)?;
        let id = self.projects.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        self.projects.push(Project {
            id,
            name: name.trim().into(),
            targets,
            custom: vec![],
            development_directory: String::new(),
            readiness: BTreeMap::new(),
        });
        Ok(id)
    }
    pub fn set_development_directory(&mut self, id: u64, directory: &str) -> R<()> {
        if directory.len() > 4096 || directory.contains('\0') {
            return Err("invalid".into());
        }
        let project = self.projects.iter_mut().find(|p| p.id == id).ok_or("scope")?;
        project.development_directory = directory.into();
        Ok(())
    }
    pub fn custom(&mut self, s: &Scope, key: &str, name: &str, kind: &str) -> R<()> {
        if !key_ok(key)
            || name.trim().is_empty()
            || name.len() > 160
            || !["secret", "config", "id"].contains(&kind)
        {
            return Err("invalid".into());
        }
        let p = self
            .projects
            .iter_mut()
            .find(|p| p.id == s.project && p.targets.contains(&s.target))
            .ok_or("scope")?;
        if catalog().iter().chain(&p.custom).any(|d| d.key == key) {
            return Err("duplicate".into());
        }
        p.custom.push(Def {
            key: key.into(),
            name: name.trim().into(),
            kind: kind.into(),
            group: "Custom".into(),
            guide: "custom".into(),
            targets: vec![s.target.clone()],
        });
        self.event(s, key, "add");
        Ok(())
    }
}
pub fn key_ok(k: &str) -> bool {
    !k.is_empty()
        && k.len() <= 100
        && !k.starts_with("GITHUB_")
        && !k.as_bytes()[0].is_ascii_digit()
        && k.bytes()
            .all(|c| c == b'_' || c.is_ascii_uppercase() || c.is_ascii_digit())
}

#[cfg(test)]
mod external_location_tests {
    use super::*;
    #[test]
    fn external_metadata_roundtrip_and_legacy_default() {
        let mut doc = Document::initial();
        doc.external_locations.insert("1:Production:APPLE_API_KEY".into(), ("Keychain: release API".into(), "Notarization".into()));
        let mut value = serde_json::to_value(&doc).unwrap();
        let restored: Document = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(restored.external_locations, doc.external_locations);
        value.as_object_mut().unwrap().remove("external_locations");
        let legacy: Document = serde_json::from_value(value).unwrap();
        assert!(legacy.external_locations.is_empty());
    }
}
