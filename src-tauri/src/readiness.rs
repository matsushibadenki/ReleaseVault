//! Vault checklist for each distribution and environment. Never reads credential values.
use crate::{
    expiry::{self, State as Expiry},
    model::{Document, Scope, ENVS},
};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

const UPDATER: &[&str] = &[
    "TAURI_SIGNING_PRIVATE_KEY",
    "TAURI_UPDATER_PUBLIC_KEY",
    "TAURI_UPDATER_ENDPOINT",
];
const GPG: &[&str] = &["GPG_KEY_ID", "GPG_PRIVATE_KEY"];
const PFX: &[&str] = &["WINDOWS_PFX", "WINDOWS_PFX_PASSWORD"];
const AZURE: &[&str] = &[
    "AZURE_TENANT_ID",
    "AZURE_CLIENT_ID",
    "AZURE_SIGNING_ENDPOINT",
];
const NOTARY_API: &[&str] = &["APPLE_API_ISSUER", "APPLE_API_KEY", "APPLE_API_KEY_P8"];
const NOTARY_ACCOUNT: &[&str] = &["APPLE_ID", "APPLE_PASSWORD"];

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Switch {
    #[default]
    Auto,
    Enabled,
    Disabled,
}
impl Switch {
    fn required(self, detected: bool) -> bool {
        match self {
            Self::Auto => detected,
            Self::Enabled => true,
            Self::Disabled => false,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MacSigning {
    #[default]
    Auto,
    Certificate,
    Identity,
    External,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Notarization {
    #[default]
    Auto,
    Account,
    Api,
    External,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum WindowsSigning {
    #[default]
    Auto,
    Pfx,
    Azure,
    Identity,
    External,
}

#[derive(Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Policy {
    pub mac_signing: MacSigning,
    pub notarization: Notarization,
    pub windows_signing: WindowsSigning,
    pub updater: Switch,
    pub gpg: Switch,
    pub required: BTreeSet<String>,
    pub optional: BTreeSet<String>,
}

fn updater_target(target: &str) -> bool {
    matches!(
        target,
        "mac-direct" | "windows-direct" | "windows-exe" | "linux-appimage"
    )
}
fn gpg_target(target: &str) -> bool {
    matches!(target, "linux-appimage" | "linux-deb" | "linux-rpm")
}

impl Document {
    pub fn set_readiness_policy(&mut self, scope: &Scope, policy: Policy) -> crate::vault::R<()> {
        let defs = self.defs(scope)?;
        let items_valid = policy.required.is_disjoint(&policy.optional)
            && policy
                .required
                .iter()
                .chain(&policy.optional)
                .all(|key| defs.iter().any(|def| def.key == *key));
        let target = scope.target.as_str();
        if !items_valid
            || (target != "mac-direct"
                && (policy.mac_signing != MacSigning::Auto
                    || policy.notarization != Notarization::Auto))
            || (!matches!(target, "windows-direct" | "windows-exe")
                && policy.windows_signing != WindowsSigning::Auto)
            || (!updater_target(target) && policy.updater != Switch::Auto)
            || (!gpg_target(target) && policy.gpg != Switch::Auto)
        {
            return Err("readiness-policy".into());
        }
        let project = self
            .projects
            .iter_mut()
            .find(|p| p.id == scope.project)
            .ok_or("scope")?;
        if policy == Policy::default() {
            project.readiness.remove(target);
        } else {
            project.readiness.insert(target.into(), policy);
        }
        self.event(scope, target, "readiness-settings");
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Requirement {
    Required,
    Conditional,
    Optional,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum State {
    Missing,
    Invalid,
    Expired,
    Soon,
}

#[derive(Serialize)]
pub struct Item {
    pub key: String,
    pub name: String,
    pub guide: String,
    pub requirement: Requirement,
    pub present: bool,
    pub issues: Vec<State>,
    pub expires: Option<String>,
    pub actions_name: Option<String>,
}

#[derive(Serialize)]
pub struct Channel {
    pub scope: Scope,
    pub project: String,
    pub items: Vec<Item>,
}

#[derive(Serialize)]
pub struct Overview {
    pub as_of: String,
    pub channels: Vec<Channel>,
}

fn baseline(target: &str) -> &[&str] {
    match target {
        "mac-direct" => &["APPLE_TEAM_ID", "APPLE_BUNDLE_ID", "RELEASE_REPOSITORY"],
        "mac-store" => &[
            "APPLE_TEAM_ID",
            "APPLE_BUNDLE_ID",
            "APPLE_STORE_CERTIFICATE",
            "APPLE_PROVISIONING_PROFILE",
            "APPLE_APP_SANDBOX",
        ],
        "ios" | "ipados" => &[
            "APPLE_TEAM_ID",
            "APPLE_BUNDLE_ID",
            "APPLE_STORE_CERTIFICATE",
            "APPLE_PROVISIONING_PROFILE",
        ],
        "android-play" => &[
            "ANDROID_PACKAGE_NAME",
            "PLAY_UPLOAD_KEYSTORE",
            "PLAY_UPLOAD_KEY_ALIAS",
            "PLAY_UPLOAD_KEYSTORE_PASSWORD",
        ],
        "android-apk" => &[
            "ANDROID_PACKAGE_NAME",
            "ANDROID_KEYSTORE",
            "ANDROID_KEY_ALIAS",
            "ANDROID_KEYSTORE_PASSWORD",
        ],
        "windows-direct" | "windows-exe" => &["WINDOWS_PUBLISHER"],
        "windows-msix" => &[
            "WINDOWS_PUBLISHER",
            "MS_STORE_PRODUCT_ID",
            "MS_PACKAGE_IDENTITY",
        ],
        "linux-flatpak" => &["FLATPAK_ID"],
        "linux-snap" => &["SNAPCRAFT_STORE_CREDENTIALS"],
        _ => &[],
    }
}

fn conditional(d: &Document, scope: &Scope, policy: &Policy) -> Vec<&'static str> {
    let has = |key: &str| d.entry(scope, key).is_ok() || d.actions_mapping(scope, key).is_some();
    let any = |keys: &[&str]| keys.iter().any(|key| has(key));
    let mut required = Vec::new();
    match scope.target.as_str() {
        "mac-direct" => {
            match policy.mac_signing {
                MacSigning::Auto => {
                    required.push(
                        if !has("APPLE_SIGNING_IDENTITY") || has("APPLE_CERTIFICATE") {
                            "APPLE_CERTIFICATE"
                        } else {
                            "APPLE_SIGNING_IDENTITY"
                        },
                    );
                }
                MacSigning::Certificate => required.push("APPLE_CERTIFICATE"),
                MacSigning::Identity => required.push("APPLE_SIGNING_IDENTITY"),
                MacSigning::External => {}
            }
            let credentials = match policy.notarization {
                Notarization::Api => NOTARY_API,
                Notarization::Account => NOTARY_ACCOUNT,
                Notarization::External => &[],
                Notarization::Auto => {
                    if has("APPLE_API_KEY_P8")
                        || (any(NOTARY_API) && !NOTARY_ACCOUNT.iter().all(|key| has(key)))
                    {
                        NOTARY_API
                    } else {
                        NOTARY_ACCOUNT
                    }
                }
            };
            required.extend_from_slice(credentials);
        }
        "windows-direct" | "windows-exe" => match policy.windows_signing {
            WindowsSigning::Auto => {
                if any(PFX) {
                    required.extend_from_slice(PFX);
                }
                if any(AZURE) {
                    required.extend_from_slice(AZURE);
                }
            }
            WindowsSigning::Pfx => required.extend_from_slice(PFX),
            WindowsSigning::Azure => required.extend_from_slice(AZURE),
            WindowsSigning::Identity => required.push("WINDOWS_SIGNING_IDENTITY"),
            WindowsSigning::External => {}
        },
        target if gpg_target(target) && policy.gpg.required(any(GPG)) => {
            required.extend_from_slice(GPG);
        }
        _ => {}
    }
    if updater_target(&scope.target)
        && policy
            .updater
            .required(any(UPDATER) || has("TAURI_SIGNING_PRIVATE_KEY_PASSWORD"))
    {
        required.extend_from_slice(UPDATER);
    }
    required
}

fn channel(d: &Document, scope: Scope, project: &str, today: NaiveDate) -> Channel {
    let baseline = baseline(&scope.target);
    let default_policy = Policy::default();
    let policy = d
        .project(&scope)
        .ok()
        .and_then(|project| project.readiness.get(&scope.target))
        .unwrap_or(&default_policy);
    let conditional = conditional(d, &scope, policy);
    let mut items = Vec::new();
    for def in d.defs(&scope).unwrap_or_default() {
        let key = def.key.as_str();
        let requirement = if policy.required.contains(key) {
            Requirement::Required
        } else if policy.optional.contains(key) || def.guide == "custom" {
            Requirement::Optional
        } else if baseline.contains(&key) {
            Requirement::Required
        } else if conditional.contains(&key) {
            Requirement::Conditional
        } else {
            Requirement::Optional
        };
        let entry = d.entry(&scope, key).ok();
        let mapping = d.actions_mapping(&scope, key);
        let mut issues = Vec::new();
        if let Some(entry) = entry {
            issues.extend(
                expiry::assess(def, entry, today)
                    .0
                    .into_iter()
                    .filter_map(|state| match state {
                        Expiry::Invalid => Some(State::Invalid),
                        Expiry::Expired => Some(State::Expired),
                        Expiry::Soon => Some(State::Soon),
                        _ => None,
                    }),
            );
        } else if requirement != Requirement::Optional {
            issues.push(State::Missing);
        }
        let expires = entry.and_then(|entry| {
            NaiveDate::parse_from_str(&entry.expires, "%Y-%m-%d")
                .ok()
                .map(|date| date.to_string())
        });
        if requirement != Requirement::Optional
            || expires.is_some()
            || !issues.is_empty()
            || mapping.is_some()
        {
            items.push(Item {
                key: def.key.clone(),
                name: def.name.clone(),
                guide: def.guide.clone(),
                requirement,
                present: entry.is_some(),
                issues,
                expires,
                actions_name: mapping.map(|mapping| mapping.name.clone()),
            });
        }
    }
    Channel {
        scope,
        project: project.into(),
        items,
    }
}

pub fn overview(d: &Document, today: NaiveDate) -> Overview {
    let mut channels = Vec::new();
    for project in &d.projects {
        for target in &project.targets {
            for env in ENVS {
                channels.push(channel(
                    d,
                    Scope {
                        project: project.id,
                        target: target.clone(),
                        env: env.into(),
                    },
                    &project.name,
                    today,
                ));
            }
        }
    }
    Overview {
        as_of: today.to_string(),
        channels,
    }
}
