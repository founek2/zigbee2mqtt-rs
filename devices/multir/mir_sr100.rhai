// MultIR MIR-SR100 — Zigbee SR100 siren
// Port of the zigbee-herdsman-converters definition (src/devices/multir.ts, "MIR-SR100").

device(#{
    zigbee_model: ["MIR-SR100"],
    model: "MIR-SR100",
    vendor: "MultIR",
    description: "Zigbee SR100 siren",
    disable_default_response: true,
    device_type: "EndDevice",

    exposes: [
        e::composite("warning", "warning", access::SET).with_feature(e::enum_("level", access::SET, ["low", "medium", "high", "very_high"]).with_description("Sound level")).with_feature(e::binary("strobe", access::SET, "ON", "OFF").with_description("Turn on/off the strobe (light) during warning")).with_feature(e::numeric("duration", access::SET).with_unit("s").with_description("Duration of the warning in seconds").with_value_min(1).with_value_max(1800)).with_feature(e::numeric("strobe_duty_cycle", access::SET).with_description("Length of the flash cycle").with_value_min(0).with_value_max(10)),
    ],
    to_zigbee: [#{ key: ["warning"], convert_set: |key, value, meta| { let modes = [["stop", 0], ["burglar", 1], ["fire", 2], ["emergency", 3], ["police_panic", 4], ["fire_panic", 5], ["emergency_panic", 6]]; let levels = [["low", 0], ["medium", 1], ["high", 2], ["very_high", 3]]; let mode = if js_truthy(value.mode) { value.mode } else { "emergency" }; let level = if js_truthy(value.level) { value.level } else { "medium" }; let strobe = value.strobe == true || value.strobe == "true" || value.strobe == "ON"; let info = (get_from_lookup(mode, modes) << 4) + (if strobe { 4 } else { 0 }) + get_from_lookup(level, levels); #{ actions: [zcl::command("ssIasWd", "startWarning", #{ startwarninginfo: info, warningduration: if value.duration != () { value.duration } else { 10 }, strobedutycycle: if value.strobe_duty_cycle != () { value.strobe_duty_cycle * 10 } else { 0 }, strobelevel: if value.strobe_level != () { get_from_lookup(value.strobe_level, levels) } else { 2 } })], state: #{ warning: value } } } }],

    extend: [
        on_off(#{ power_on_behavior: false }),
        ias_zone_alarm(#{ zone_type: "alarm", zone_attributes: ["alarm_1", "tamper"] }),
    ],
});
