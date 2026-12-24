// AsteroID sensor units (asteroid.ts): what their `meta.overrideHaDiscoveryPayload` shares. The
// probe's connection status (`sensor_status`) gets the probe's name, and a measurement is
// unavailable in Home Assistant while the probe reports an error.

// `const tpl = payload.value_template ?? payload.val_tpl ?? ""`
fn template(payload) {
    payload.value_template ?? payload.val_tpl ?? ""
}

// `if (tpl.includes("sensor_status")) payload.name = probe`
fn probe_name(payload, probe) {
    if template(payload).contains("sensor_status") {
        payload.name = probe;
    }
    payload
}

// A measurement of `classes` also needs `sensor_status` to be "OK" to be available.
fn probe_availability(payload, classes) {
    let cls = payload.device_class ?? payload.dev_cla;
    if !classes.contains(cls) {
        return payload;
    }
    let topic = payload.state_topic ?? payload.stat_t;
    if topic == () || topic == "" {
        return payload;
    }
    let status = #{
        topic: topic,
        value_template: "{{ 'online' if value_json.sensor_status | default('ERROR') == 'OK' else 'offline' }}",
        payload_available: "online",
        payload_not_available: "offline",
    };
    if type_of(payload.availability) == "array" {
        payload.availability.push(status);
    } else {
        payload.availability = [status];
    }
    payload.availability_mode = "all";
    payload
}
