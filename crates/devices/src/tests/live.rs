//! A device as the core keeps it, for tests of converters that go on over several messages: what
//! they change (the database record, the state, timers) is there for the next one.

use std::collections::VecDeque;

use anyhow::{Result, bail};
use serde_json::{Value as Json, json};

use super::herdsman_fixtures::action_json;
use super::*;
use crate::utils::advance_clock;
use model::database::{BindRecord, BindTarget};
use protocol::types::Ieee;

/// A request that failed: the error, with the ZCL status if the device answered with one.
#[derive(Clone, Copy, Debug, thiserror::Error)]
#[error("{0}")]
pub(super) struct Failed(pub &'static str, pub Option<u8>);

/// How the device answers a request: the values read, or how it failed.
pub(super) type Answer = Result<Json, Failed>;

pub(super) struct Live {
    reg: Registry,
    pub def: Arc<Definition>,
    pub dev: DeviceRecord,
    pub state: Payload,
    pub options: Payload,
    /// The answers to the next requests
    pub answers: VecDeque<Answer>,
    /// The answers when there are no [`Self::answers`]; without one a request succeeds and
    /// reads nothing
    pub answer: fn(&Action) -> Option<Answer>,
    sent: Vec<Action>,
    published: Vec<Json>,
    timers: Vec<(String, u64, Action)>,
    warnings: Vec<String>,
    saved: Vec<Json>,
    /// How often the device's exposes were announced as changed
    pub exposes_changed: usize,
    /// The transaction sequence number of the last frame [`Self::next_tsn`] gave
    tsn: u8,
}

impl Live {
    pub fn new(dev: DeviceRecord) -> Self {
        let reg = registry();
        let def = reg.find_device(&dev).expect("definition");
        Self {
            reg,
            def,
            dev,
            state: Payload::new(),
            options: Payload::new(),
            answers: VecDeque::new(),
            answer: |_| None,
            sent: vec![],
            published: vec![],
            timers: vec![],
            warnings: vec![],
            saved: vec![],
            exposes_changed: 0,
            tsn: 0,
        }
    }

    /// A transaction sequence number of its own for the next received frame.
    pub fn next_tsn(&mut self) -> u8 {
        self.tsn = self.tsn.wrapping_add(1);
        self.tsn
    }

    /// The requests sent since the last call, as the fixtures of herdsman's converters have them.
    pub fn sent(&mut self) -> Vec<Json> {
        (self.requests().iter())
            .map(|request| action_json(&self.def, request, false))
            .collect()
    }

    /// The requests sent since the last call.
    pub fn requests(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.sent)
    }

    /// The states published besides the results of converters since the last call.
    pub fn published(&mut self) -> Vec<Json> {
        std::mem::take(&mut self.published)
    }

    pub fn warnings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.warnings)
    }

    /// The attributes converters saved to the cache since the last call.
    pub fn saved(&mut self) -> Vec<Json> {
        std::mem::take(&mut self.saved)
    }

    /// The pending timers: their key and delay.
    pub fn timers(&self) -> Vec<(&str, u64)> {
        (self.timers.iter())
            .map(|(key, ms, _)| (key.as_str(), *ms))
            .collect()
    }

    /// Runs the timer `key` as if its time had come.
    pub fn fire(&mut self, key: &str) {
        let index = (self.timers.iter().position(|(k, ..)| k == key)).expect("a pending timer");
        let (_, ms, action) = self.timers.remove(index);
        advance_clock(ms);
        self.run(&[action]).expect("the timer's action");
    }

    /// `f` with the meta of the device now.
    fn with_meta<R>(&self, f: impl FnOnce(&Registry, &Definition, &Meta) -> R) -> R {
        let dev = Arc::new(self.dev.test_copy());
        let meta = Meta::new(
            &self.def,
            &dev,
            self.reg.store(),
            &self.options,
            &self.state,
        );
        f(&self.reg, &self.def, &meta)
    }

    /// A `/set` of one key: the state it gives, which the device then has.
    pub fn set(&mut self, key: &str, value: Json) -> Result<Json> {
        self.set_in(key, json!({ key: value }))
    }

    /// [`Self::set`] of `key` in a `/set` of `message`, routed as `App::set_on` does
    /// ([`Registry::convert_routed`]). The state is the converter's (without the endpoint name).
    pub fn set_in(&mut self, key: &str, message: Json) -> Result<Json> {
        let message = data(message);
        let result = self.convert(key, Verb::Set, &message)?;
        let mut state = result.state;
        state.extend(self.run(&result.actions)?);
        self.state.extend(state.clone());
        Ok(Json::Object(state))
    }

    /// A `/get` of one key: what its converter's `convertGet` sends, routed as `App::get_on`
    /// does.
    pub fn get(&mut self, key: &str) -> Result<()> {
        let result = self.convert(key, Verb::Get, &data(json!({ key: "" })))?;
        self.run(&result.actions).map(drop)
    }

    /// The converter of `key` (in `message`) run as a `/set` or `/get` runs it.
    fn convert(&self, key: &str, verb: Verb, message: &Payload) -> Result<SetResult> {
        self.with_meta(|reg, def, meta| {
            let routed = reg.route(def, &self.dev, None, key)?;
            anyhow::ensure!(routed.converter.is_some(), "no converter for '{key}'");
            Ok(reg.convert_routed(def, &routed, verb, &message[key], message, *meta)?)
        })
    }

    /// A message of the device: the state it gives, which the device then has.
    pub fn receive(&mut self, msg: &ZclMessage) -> Json {
        // the core keeps what a device reports before its converters run
        if matches!(
            msg.msg_type,
            MessageType::AttributeReport | MessageType::ReadResponse
        ) {
            self.cache(Some(msg.endpoint), &msg.cluster, &msg.data);
        }
        let (payload, actions) = self.with_meta(|reg, def, meta| {
            let payload = reg.convert_from_zigbee(def, msg, meta);
            (payload, reg.respond(def, msg, meta))
        });
        self.state.extend(payload.clone());
        if let Err(e) = self.run(&actions) {
            self.warnings.push(format!("{e:#}"));
        }
        Json::Object(payload)
    }

    pub fn event(&mut self, event: DeviceEvent) {
        let actions = self.with_meta(|reg, def, meta| reg.event_actions(def, event, meta));
        self.run_each(&actions);
    }

    pub fn options_changed(&mut self, options: Json) {
        let from = self.options.clone();
        self.options.extend(data(options));
        let change = OptionsChange {
            from,
            to: self.options.clone(),
        };
        let actions =
            self.with_meta(|reg, def, meta| reg.options_changed_actions(def, &change, meta));
        self.run_each(&actions);
    }

    pub fn configure(&mut self) -> Result<()> {
        let actions = self.def.configure.clone();
        self.run(&actions).map(drop)
    }

    /// The actions of the definition's poll number `index`, once.
    pub fn poll(&mut self, index: usize) {
        let actions = self.def.poll[index].actions.clone();
        self.run_each(&actions);
    }

    /// Steps of which one that fails doesn't keep the next from running.
    fn run_each(&mut self, actions: &[Action]) {
        for action in actions {
            if let Err(e) = self.run(std::slice::from_ref(action)) {
                self.warnings.push(format!("{e:#}"));
            }
        }
    }

    /// Runs `actions` as the core does; the state their continuations return.
    fn run(&mut self, actions: &[Action]) -> Result<Payload> {
        let mut state = Payload::new();
        for action in actions {
            state.extend(self.run_one(action)?);
        }
        Ok(state)
    }

    fn run_one(&mut self, action: &Action) -> Result<Payload> {
        match action {
            Action::ReadThen(then) => return self.read_then(then),
            Action::Try { actions, fallback } => {
                if let Err(e) = self.run(actions) {
                    self.caught(&format!("{e:#}"), fallback)?;
                }
            }
            Action::Optional(action) => drop(self.run(std::slice::from_ref(action))),
            Action::AllSettled(actions) => {
                let mut first = None;
                for a in actions {
                    if let Err(e) = self.run_one(a) {
                        first.get_or_insert(e);
                    }
                }
                if let Some(e) = first {
                    return Err(e);
                }
            }
            // a failure with a listed ZCL status runs its handler instead
            Action::OnStatus { actions, on_status } => {
                if let Err(e) = self.run(actions) {
                    let status = e.downcast_ref::<Failed>().and_then(|f| f.1);
                    let handler = on_status.iter().find(|(code, _)| Some(*code) == status);
                    return match handler {
                        Some((_, handler)) => self.run(handler),
                        None => Err(e),
                    };
                }
            }
            Action::Serialized { actions, .. } => return self.run(actions),
            Action::SetDeviceField { field, value, .. } => self.set_field(field, value),
            Action::CacheState(payload) => self.state.extend(payload.clone()),
            Action::PublishState(payload) | Action::PublishBefore(payload) => {
                self.state.extend(payload.clone());
                self.published.push(Json::Object(payload.clone()));
            }
            Action::Fail(error) => bail!("{error}"),
            Action::ExposesChanged => self.exposes_changed += 1,
            Action::Log { message, .. } => self.warnings.push(message.clone()),
            Action::Timer { key, ms, action } => {
                self.timers.push((key.clone(), *ms, (**action).clone()));
            }
            Action::CancelTimers { key } => self.timers.retain(|(k, ..)| k != key),
            Action::Zcl(ZclAction::SaveAttributes {
                endpoint,
                cluster,
                data,
            }) => {
                let endpoint = self.cache(*endpoint, cluster, data);
                // several saves in a row are as one, as the recorder has them
                match self.saved.last_mut() {
                    Some(last) if last["endpoint"] == endpoint && last["cluster"] == **cluster => {
                        let attributes = last["attributes"].as_object_mut().expect("attributes");
                        attributes.extend(data.clone());
                    }
                    _ => (self.saved).push(
                        json!({"endpoint": endpoint, "cluster": cluster, "attributes": data}),
                    ),
                }
            }
            // a change of the record, no request
            Action::RemoveEndpoint { endpoint } => {
                self.dev.remove_endpoint(*endpoint);
            }
            Action::AttachCluster { .. } => {}
            // the recorder's clock moves on by a pause, as herdsman's `setTimeout` takes it
            Action::Wait { ms } => advance_clock(*ms),
            Action::Retry {
                attempts,
                pause_ms,
                actions,
                options,
            } => return self.retry((*attempts, *pause_ms), actions, options.as_deref()),
            Action::Zcl(ZclAction::Bind {
                endpoint,
                cluster,
                to,
            }) => {
                drop(self.request(action)?);
                let record = self.bind_record(cluster, to.as_ref());
                let ep = self.dev.endpoint_mut(endpoint.unwrap_or(1));
                if !ep.binds.contains(&record) {
                    ep.binds.push(record);
                }
            }
            // herdsman's "no bind present, skipping" without a recorded binding
            Action::Zcl(ZclAction::Unbind {
                endpoint,
                cluster,
                to,
            }) => {
                let record = self.bind_record(cluster, to.as_ref());
                let ep = endpoint.unwrap_or(1);
                if self
                    .dev
                    .endpoint(ep)
                    .is_some_and(|e| e.binds.contains(&record))
                {
                    drop(self.request(action)?);
                    self.dev.endpoint_mut(ep).binds.retain(|b| *b != record);
                }
            }
            other => match other.lower() {
                Some(lowered) => return self.run_one(&lowered),
                None => drop(self.request(other)?),
            },
        }
        Ok(Payload::new())
    }

    /// Keeps attribute values in the device's cache; the endpoint, its first without one.
    /// [`Action::Retry`] as the core runs it, the clock moving on by each pause.
    fn retry(
        &mut self,
        (attempts, pause_ms): (u32, u64),
        actions: &[Action],
        options: Option<&RetryOptions>,
    ) -> Result<Payload> {
        let growing = options.is_some_and(|o| o.growing_pause);
        let attempts = attempts.max(1);
        for attempt in 1.. {
            match self.run(actions) {
                Ok(state) => return Ok(state),
                Err(e) if attempt >= attempts => return Err(e),
                Err(_) => advance_clock(pause_ms * if growing { u64::from(attempt) } else { 1 }),
            }
        }
        unreachable!("the loop returns at the last attempt")
    }

    fn cache(&mut self, endpoint: Option<u8>, cluster: &str, data: &Payload) -> u8 {
        let endpoint = endpoint.unwrap_or_else(|| self.dev.ep_list.first().copied().unwrap_or(1));
        self.dev
            .endpoint_mut(endpoint)
            .cache_attributes(cluster, data);
        endpoint
    }

    fn caught(&mut self, error: &str, fallback: &[Action]) -> Result<()> {
        let text = |text: &str| text.replace(Action::CAUGHT_ERROR, error);
        for action in fallback {
            match action {
                Action::Fail(message) => bail!("{}", text(message)),
                Action::Log { message, .. } => self.warnings.push(text(message)),
                other => drop(self.run_one(other)),
            }
        }
        Ok(())
    }

    /// Sends a request; what the device answers.
    fn request(&mut self, request: &Action) -> Result<Payload, Failed> {
        self.sent.push(request.clone());
        let answer = (self.answers.pop_front()).or_else(|| (self.answer)(request));
        answer.unwrap_or(Ok(json!({}))).map(data)
    }

    fn read_then(&mut self, then: &ReadThen) -> Result<Payload> {
        let mut answer = Ok(Payload::new());
        if let Some(read) = &then.read {
            let read = if then.options == ZclOptions::default() {
                Action::Zcl(read.clone())
            } else {
                Action::WithOptions {
                    options: then.options,
                    action: Box::new(read.clone()),
                }
            };
            answer = self.request(&read);
        }
        let (values, failed) = match answer {
            Ok(values) => (values, None),
            Err(failed) if then.on_failure == ReadFailure::Continue => {
                (Payload::new(), Some(failed))
            }
            Err(failed) => return Err(failed.into()),
        };
        let result = self.with_meta(|_, def, meta| {
            (then.then.0)(&ContinuationCx {
                values: &values,
                meta,
                clusters: def.clusters(),
                group: None,
                endpoint: then.read_endpoint(),
                error: failed.map(|f| f.0),
                status: failed.and_then(|f| f.1),
                coordinator: Ieee(0),
            })
        })?;
        let mut state = result.state;
        state.extend(self.run(&result.actions)?);
        Ok(state)
    }

    /// The binding a bind records; to the coordinator (`Ieee(0)`) without a target.
    fn bind_record(&self, cluster: &str, to: Option<&BindTarget>) -> BindRecord {
        let cluster = (self.def.clusters().resolve_cluster(cluster))
            .or_else(|| cluster.parse().ok())
            .unwrap_or_else(|| panic!("unknown cluster {cluster}"));
        let target = to.cloned().unwrap_or(BindTarget::Endpoint {
            ieee: Ieee(0),
            endpoint: 1,
        });
        BindRecord { cluster, target }
    }

    fn set_field(&mut self, field: &DeviceField, value: &Json) {
        match field {
            DeviceField::Meta(key) if value.is_null() => drop(self.dev.meta.remove(key)),
            DeviceField::Meta(key) => drop(self.dev.meta.insert(key.clone(), value.clone())),
            DeviceField::SwBuildId => self.dev.sw_build_id = value.as_str().map(Into::into),
            DeviceField::ModelId => self.dev.model_id = value.as_str().map(Into::into),
            // nothing here reads it
            DeviceField::CheckinInterval | DeviceField::PowerSource => {}
            other => panic!("{other:?} isn't kept"),
        }
    }
}
