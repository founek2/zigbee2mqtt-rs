// Nous DZ — DIN Switch (with power monitoring via polling)
// Port of the zigbee-herdsman-converters definition "TS011F_din_smart_relay_polling"
// (src/devices/tuya.ts); Nous DZ is its whitelabel identified by the manufacturer name
// `tuya.whitelabel("Nous", "DZ", ..., ["_TZ3000_2iiimqs9"])`.
//
// Native building blocks: fz::on_off / electrical_measurement / metering, tz::on_off,
// tuya::base(), tuya::electricity_measurement_poll(). The Tuya specific genOnOff attributes
// (power outage memory, LED indicator) are written in Rhai below.

// tuya.fz.power_outage_memory: genOnOff `moesStartUpOnOff` (0x8002)
fn power_outage_memory_name(v) {
    switch v { 0 => "off", 1 => "on", 2 => "restore", _ => () }
}

// tuya.fz.relay_din_led_indicator: genOnOff `tuyaBacklightMode` (0x8001)
fn indicator_mode_name(v) {
    switch v { 0 => "off", 1 => "on_off", 2 => "off_on", _ => () }
}

// utils.getFromLookup
fn lookup(key, value, table) {
    let v = table[value.to_string().to_lower()];
    if v == () { throw `Value '${value}' is not allowed for '${key}', expected one of ${table.keys()}`; }
    v
}

device(#{
    fingerprint: [#{ model_id: "TS011F", manufacturer_name: "_TZ3000_2iiimqs9" }],
    model: "DZ",
    vendor: "Nous",
    description: "DIN Switch (with power monitoring via polling)",
    ota: true,

    exposes: [
        e::switch_(),
        e::power(),
        e::current(),
        e::voltage(),
        e::energy(),
        e::enum_("power_outage_memory", access::ALL, ["on", "off", "restore"]).with_description("Recover state after power outage"),
        e::enum_("indicator_mode", access::STATE_SET, ["off", "on_off", "off_on"]).with_description("Relay LED indicator mode"),
    ],

    from_zigbee: [
        fz::on_off(),
        fz::electrical_measurement(),
        fz::metering(),
        #{
            cluster: "genOnOff",
            types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.moesStartUpOnOff;
                if v == () { return (); }
                #{ power_outage_memory: power_outage_memory_name(v) }
            },
        },
        // herdsman checks attribute "32769", but the Tuya genOnOff cluster extension names it
        // `tuyaBacklightMode`; both are accepted here.
        #{
            cluster: "genOnOff",
            types: ["attributeReport", "readResponse"],
            convert: |msg, meta| {
                let v = msg.data.tuyaBacklightMode ?? msg.data["32769"];
                if v == () { return (); }
                let mode = indicator_mode_name(v);
                if mode == () { return (); }
                #{ indicator_mode: mode }
            },
        },
    ],

    to_zigbee: [
        tz::on_off(),
        // tuya.tz.power_on_behavior_1
        #{
            key: ["power_on_behavior", "power_outage_memory"],
            convert_set: |key, value, meta| {
                let table = if key == "power_on_behavior" { #{ off: 0, on: 1, previous: 2 } }
                            else { #{ off: 0, on: 1, restore: 2 } };
                let state = #{};
                state[key] = value;
                #{ actions: [zcl::write("genOnOff", "moesStartUpOnOff", "enum8", lookup(key, value, table))], state: state }
            },
            convert_get: |key, meta| [zcl::read("genOnOff", ["moesStartUpOnOff"])],
        },
        // tuya.tz.relay_din_led_indicator (write only)
        #{
            key: ["indicator_mode"],
            convert_set: |key, value, meta| {
                let mode = value.to_lower();
                let v = lookup(key, mode, #{ off: 0, on_off: 1, off_on: 2 });
                #{ actions: [zcl::write("genOnOff", 0x8001, "enum8", v)], state: #{ indicator_mode: mode } }
            },
        },
    ],

    configure: [
        zcl::bind("genOnOff"),
        zcl::bind("haElectricalMeasurement"),
        zcl::bind("seMetering"),
        zcl::report("haElectricalMeasurement", "rmsVoltage", 5, 3600, 5),
        zcl::report("haElectricalMeasurement", "rmsCurrent", 5, 3600, 50),
        zcl::report("haElectricalMeasurement", "activePower", 5, 3600, 10),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 257),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }),
    ],

    // The device does not report electrical measurements: rmsVoltage / rmsCurrent / activePower
    // are read every 60 s (option `measurement_poll_interval`, -1 disables).
    extend: [tuya::base(), tuya::electricity_measurement_poll()],
});
