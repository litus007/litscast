//! Build the editor from the daemon's catalogue and this collection. Keep
//! custom action arguments and additional bindings made by other clients.
use litscast_protocol::Setup;
use litscast_protocol::hotkeys::{Binding, Catalogue, Hotkeys};
use serde_json::{Value, json};

use crate::model;

pub(super) struct Row {
    pub group: &'static str,
    pub label: String,
    pub key: String,
    pub binding: Binding,
    pub id: Option<String>,
}

impl Row {
    pub fn binding_id(&self, current: &Hotkeys) -> String {
        if let Some(id) = &self.id {
            return id.clone();
        }
        let mut base = self.binding.action.clone();
        for arg in self
            .binding
            .args
            .as_object()
            .into_iter()
            .flat_map(|args| args.values())
            .filter_map(Value::as_str)
        {
            base.push('-');
            base.push_str(arg);
        }
        // Disabled entries still own their ids.
        let configured = current
            .configured
            .value
            .as_ref()
            .and_then(Value::as_object)
            .into_iter()
            .flat_map(|map| map.keys());
        model::new_id(
            &base,
            current
                .bindings
                .keys()
                .chain(configured)
                .map(String::as_str),
        )
    }
}

pub(super) fn rows(setup: Option<&Setup>, catalogue: &Catalogue, current: &Hotkeys) -> Vec<Row> {
    let mut unused: Vec<_> = current.bindings.iter().collect();
    let mut out = Vec::new();
    let mut add = |group: &'static str, action: &str, args: Value, label: String| {
        if !catalogue.actions.iter().any(|a| a.id == action) {
            return;
        }
        let key = format!("{action}:{args}");
        let found = unused
            .iter()
            .position(|(_, b)| b.action == action && b.args == args);
        let (id, binding) = match found {
            Some(index) => {
                let (id, binding) = unused.remove(index);
                (Some(id.clone()), binding.clone())
            }
            None => (
                None,
                Binding {
                    action: action.into(),
                    args,
                    keys: String::new(),
                },
            ),
        };
        out.push(Row {
            group,
            label,
            key,
            binding,
            id,
        });
    };
    for (action, label) in [
        ("cover.toggle", "Tapa o destapa"),
        ("cover.on", "Tapa"),
        ("cover.off", "Destapa"),
    ] {
        add("Tapa", action, json!({}), label.into());
    }
    for group in ["Recording", "Retransmissió", "Búfer de repetició"] {
        for action in catalogue.actions.iter().filter(|a| a.group == group) {
            let args = if action.id == "recording.marker" {
                json!({"label":"Marca"})
            } else {
                json!({})
            };
            add(group, &action.id, args, action.label.clone());
        }
    }
    if let Some(setup) = setup {
        for scene in &setup.scenes {
            add(
                "Scenes",
                "scene.switch",
                json!({"scene":scene.id}),
                format!("Canvia a «{}»", model::scene_name(scene)),
            );
        }
    }
    add(
        "Mode estudi",
        "studio.toggle",
        json!({}),
        "Activa o desactiva el mode estudi".into(),
    );
    add(
        "Mode estudi",
        "transition.take",
        json!({}),
        "Transició (previsualització al programa)".into(),
    );
    if let Some(setup) = setup {
        for source in setup.sources.iter().filter(|s| s.kind.has_audio()) {
            for (action, verb) in [
                ("audio.mute", "Mute"),
                ("audio.unmute", "Unmute"),
                ("audio.toggle", "Commuta el silenci:"),
                ("audio.push_to_talk", "Prémer per parlar:"),
                ("audio.push_to_mute", "Prèmer per silenciar:"),
            ] {
                add(
                    "Audio",
                    action,
                    json!({"source":source.id}),
                    format!("{verb} «{}»", model::source_name(source)),
                );
            }
        }
        for source in setup.sources.iter().filter(|s| crate::zoom::able(s)) {
            add(
                "Sources",
                "source.zoom_to_mouse",
                json!({"source":source.id}),
                format!("Zoom al ratolí a «{}»", model::source_name(source)),
            );
        }
        for scene in &setup.scenes {
            let mut items: Vec<_> = scene.items.iter().rev().collect();
            while let Some(item) = items.pop() {
                items.extend(item.children.iter().rev());
                // item.toggle uses a scene-wide id or the legacy source id.
                if let Some(id) = item.id.as_ref().or(item.source.as_ref()) {
                    add(
                        "Sources",
                        "item.toggle",
                        json!({"scene":scene.id,"item":id}),
                        format!(
                            "Mostra o amaga «{}» a «{}»",
                            model::item_label(setup, item),
                            model::scene_name(scene)
                        ),
                    );
                }
            }
        }
    }
    for (id, binding) in unused {
        let mut label = catalogue
            .actions
            .iter()
            .find(|a| a.id == binding.action)
            .map_or_else(|| binding.action.clone(), |action| action.label.clone());
        if let Some(args) = binding.args.as_object().filter(|args| !args.is_empty()) {
            let args: Vec<_> = args
                .iter()
                .map(|(key, value)| match value {
                    Value::String(text) => format!("{key} {text}"),
                    other => format!("{key} {other}"),
                })
                .collect();
            label.push_str(&format!(" ({})", args.join(", ")));
        }
        out.push(Row {
            group: "Altres",
            key: format!("id:{id}"),
            label,
            id: Some(id.clone()),
            binding: binding.clone(),
        });
    }
    out
}
