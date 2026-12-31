//! zigbee2mqtt's external converters (`extension/externalJS.ts`): `converter/save` and
//! `converter/remove`. The converters are Rhai scripts in the external definitions directory;
//! after a change the definitions are indexed again and `bridge/converters` is published.

use serde::Deserialize;

use super::router::{Request, Routes, route};
use super::{Empty, Result};
use crate::Bridge;
use crate::error::ApiError;
use devices::ExternalError;
use zigbee::CoreError;

pub(super) const CONVERTER_REQUESTS: Routes = &[
    ("converter/save", route::<Save>),
    ("converter/remove", route::<Remove>),
];

#[derive(Deserialize)]
struct Save {
    name: String,
    code: String,
}

#[derive(Deserialize)]
struct Remove {
    name: String,
}

impl Request for Save {
    type Response = Empty;

    async fn handle(self, b: &Bridge) -> Result<Empty> {
        if self.name.is_empty() || self.code.is_empty() {
            return Err(ApiError::InvalidPayload);
        }
        let name = rhai_name(&self.name);
        let saved = (b.app.zigbee())
            .save_external_definition(name.clone(), self.code)
            .await;
        saved.map_err(|e| external_error(e, &name, "converter/save"))?;
        b.publish_converters().await;
        Ok(Empty {})
    }
}

impl Request for Remove {
    type Response = Empty;

    async fn handle(self, b: &Bridge) -> Result<Empty> {
        if self.name.is_empty() {
            return Err(ApiError::InvalidPayload);
        }
        let removed = (b.app.zigbee())
            .remove_external_definition(self.name.clone())
            .await;
        removed.map_err(|e| external_error(e, &self.name, "converter/remove"))?;
        b.publish_converters().await;
        Ok(Empty {})
    }
}

/// zigbee2mqtt's frontend creates converters only with a JavaScript name (`my_plug.js`): the
/// Rhai script it holds is saved as `my_plug.rhai`.
fn rhai_name(name: &str) -> String {
    for ext in [".mjs", ".cjs", ".js"] {
        if let Some(stem) = name.strip_suffix(ext) {
            let rhai = format!("{stem}.rhai");
            tracing::info!("Saving '{name}' as '{rhai}': device definitions are Rhai scripts");
            return rhai;
        }
    }
    name.to_string()
}

fn external_error(e: CoreError, name: &str, request: &str) -> ApiError {
    let CoreError::External(e) = e else {
        return e.into();
    };
    match e {
        // zigbee2mqtt without `advanced.enable_external_js` has no such request
        ExternalError::Disabled => ApiError::UnsupportedRequest(request.into()),
        ExternalError::NotRhai(_) => ApiError::NotRhai,
        ExternalError::InvalidName(name) => ApiError::InvalidScriptName(name),
        ExternalError::InvalidCode(error) => ApiError::InvalidCode {
            name: name.into(),
            error,
        },
        ExternalError::NotFound(path) => ApiError::ScriptNotFound {
            name: name.into(),
            path,
        },
        ExternalError::Io(e) => ApiError::Other(e),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value as Json, json};

    use super::rhai_name;
    use crate::bridge::test_support::test_bridge_external;
    use crate::bus::Published;
    use devices::Source;
    use protocol::types::Ieee;

    const PLUG: Ieee = Ieee(0x0012_4b00_0000_0120);
    const SCRIPT: &str = r#"device(#{ zigbee_model: ["SP-120"], model: "SP-120", vendor: "Acme",
        description: "Smart plug", extend: [on_off()] });"#;

    /// The last `bridge/converters` published so far.
    fn converters(rx: &mut tokio::sync::broadcast::Receiver<std::sync::Arc<Published>>) -> Json {
        let mut last = None;
        while let Ok(p) = rx.try_recv() {
            if p.topic == "bridge/converters" {
                assert!(p.retain);
                last = Some(serde_json::from_str(p.payload.as_str()).unwrap());
            }
        }
        last.expect("bridge/converters published")
    }

    /// zigbee2mqtt `externalJS.ts` `save` / `remove`: the definitions are indexed again, so the
    /// device gets its new definition without a restart.
    #[tokio::test]
    async fn converters_are_saved_and_removed() {
        let record = json!({
            "id": 2, "type": "Router", "ieeeAddr": PLUG, "nwkAddr": 4660, "manufName": "Acme",
            "modelId": "SP-120", "epList": [1], "endpoints": {}, "interviewCompleted": true,
            "meta": {}
        });
        let (bridge, bus, dir) = test_bridge_external(
            "converters",
            "homeassistant:\n  enabled: false\n",
            &[record],
        );
        let mut rx = bus.subscribe();
        let zigbee = bridge.app.zigbee().clone();
        let source = || {
            let dev = zigbee.device(PLUG).unwrap();
            zigbee.definition_for(&dev).map(|d| d.source)
        };
        assert_eq!(source(), Some(Source::Generated));

        // zigbee2mqtt's frontend names a new converter `*.js`
        let save = json!({"name": "acme.js", "code": SCRIPT});
        let r = bridge.handle_request("converter/save", &save).await;
        assert_eq!(r.unwrap(), json!({}));
        assert_eq!(source(), Some(Source::External));
        assert_eq!(
            converters(&mut rx),
            json!([{"name": "acme.rhai", "code": SCRIPT}])
        );
        assert!(dir.join("external_converters/acme.rhai").is_file());

        // a script that doesn't load is not written
        let bad = json!({"name": "bad.rhai", "code": "device(#{ model: "});
        let r = bridge.handle_request("converter/save", &bad).await;
        let error = r.unwrap_err().to_string();
        assert!(
            error.starts_with("bad.rhai contains invalid code: "),
            "{error}"
        );
        assert!(!dir.join("external_converters/bad.rhai").exists());
        let r = bridge
            .handle_request("converter/save", &json!({"name": "x.rhai"}))
            .await;
        assert_eq!(r.unwrap_err().to_string(), "Invalid payload");
        let traversal = json!({"name": "../configuration.rhai", "code": SCRIPT});
        let r = bridge.handle_request("converter/save", &traversal).await;
        assert!(r.is_err());

        let r = bridge
            .handle_request("converter/remove", &json!({"name": "acme.rhai"}))
            .await;
        assert_eq!(r.unwrap(), json!({}));
        assert_eq!(source(), Some(Source::Generated));
        assert_eq!(converters(&mut rx), json!([]));
        let r = bridge
            .handle_request("converter/remove", &json!({"name": "acme.rhai"}))
            .await;
        let path = dir.join("external_converters/acme.rhai");
        assert_eq!(
            r.unwrap_err().to_string(),
            format!("acme.rhai ({}) doesn't exists", path.display())
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn javascript_names_of_the_frontend_become_rhai_names() {
        assert_eq!(rhai_name("my_plug.js"), "my_plug.rhai");
        assert_eq!(rhai_name("my_plug.mjs"), "my_plug.rhai");
        assert_eq!(rhai_name("acme/plug.cjs"), "acme/plug.rhai");
        assert_eq!(rhai_name("my_plug.rhai"), "my_plug.rhai");
        assert_eq!(rhai_name("my_plug.txt"), "my_plug.txt");
    }
}
