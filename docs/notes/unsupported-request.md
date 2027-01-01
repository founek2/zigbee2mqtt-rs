# Requests zigbee2mqtt doesn't know get an error response

Status: **resolved** on 2027-01-01 (hardening plan X13): only the names of zigbee2mqtt's
extensions are answered (`crates/api/src/requests/names.rs`); a name it has that
zigbee2mqtt-rs lacks (`extension/save`) gets the "not supported" error, any other name no
response. Found on 2026-12-09 while moving the request dispatch to router tables (migration
step 8.1).

## Problem

A `bridge/request/<name>` that is in none of the request tables (`BRIDGE_REQUESTS`,
`DEVICE_REQUESTS`, `GROUP_REQUESTS`) and isn't an OTA update is answered on
`bridge/response/<name>` with `{"data": {}, "status": "error", "error": "Request '<name>' is
not supported by zigbee2mqtt-rs yet"}`: `unsupported` in
[crates/api/src/requests/mod.rs](../../crates/api/src/requests/mod.rs), `ApiError::UnsupportedRequest` in
[crates/api/src/error.rs](../../crates/api/src/error.rs).

zigbee2mqtt 2.14.3 (`dist/extension/bridge.js`, `onMQTTMessage`) answers only names in its
`requestLookup`:

```js
const key = match[1].toLowerCase();
if (key in this.requestLookup) {
    ...
}
```

Any other name gets no response and no log line from the bridge extension. Other extensions
(bind, groups, networkmap, OTA, frontend) subscribe to their own names.

## Two cases to tell apart

* **Names zigbee2mqtt doesn't know at all** (`device/nope`): zigbee2mqtt sends nothing. Our
  error response is a difference.
* **Names zigbee2mqtt handles that zigbee2mqtt-rs doesn't** (`extension/save`, ..):
  zigbee2mqtt answers. Our error tells the frontend why nothing happens, which is likely worth
  keeping.

## To do

1. List zigbee2mqtt 2.14.3's request names across its extensions (`requestLookup` of
   `bridge.js`, and the topics of `bind.js`, `groups.js`, `networkMap.js`, `otaUpdate.js`,
   `frontend.js`, `externalExtensions.js`, `externalConverters.js`).
2. Decide with the user: no response for names outside that list (zigbee2mqtt's behaviour),
   and the "not supported by zigbee2mqtt-rs yet" error only for names in it.
3. Pin it in `requests_are_routed_by_name` (`crates/api/src/requests/mod.rs`) and, for the
   response, in `tests/websocket_api.rs`.
