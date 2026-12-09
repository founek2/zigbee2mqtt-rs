// Aqara SP-EUC01 — Smart plug EU
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.maeu01").
//
// Native building blocks: e::*, fz::on_off / electrical_measurement / metering /
// device_temperature, tz::on_off. Lumi specific parts are written in Rhai below.

// Decodes Lumi attribute values (a subset of herdsman's `numericAttributes2Payload`,
// covering the keys this plug reports). `data` is `msg.data` of genBasic / manuSpecificLumi.
fn lumi_attributes(data) {
    let p = #{};
    for key in data.keys() {
        let v = data[key];
        switch key {
            "1" => p.voltage = v,
            "3" => p.device_temperature = v,
            "100" => p.state = if v == 1 { "ON" } else { "OFF" },
            "149" => { p.energy = v; p.consumption = v; }
            "150" => p.voltage = v * 0.1,
            "151" => p.current = v * 0.001,
            "152" => p.power = v,
            "247" => p += lumi_attributes(lumi::parse_struct(v)),
            "512" => p.button_lock = if v == 1 { "OFF" } else { "ON" },
            "513" => p.power_outage_memory = v == 1,
            "514" => p.auto_off = v == 1,
            "515" => p.led_disabled_night = v == 1,
            "519" => p.consumer_connected = v == 1,
            "523" => p.overload_protection = precision_round(v, 2),
            "65281" => p += lumi_attributes(v),
        }
    }
    p
}

fn lumi_write(attr, data_type, value) {
    zcl::write("manuSpecificLumi", attr, data_type, value, #{ manufacturer_code: lumi::MANUFACTURER_CODE })
}

fn lumi_read(attr) {
    zcl::read("manuSpecificLumi", [attr], #{ manufacturer_code: lumi::MANUFACTURER_CODE })
}

// toZigbee converter writing a single boolean Lumi attribute
fn lumi_bool_setting(name, attr) {
    #{
        key: [name],
        convert_set: |key, value, meta| {
            let state = #{};
            state[key] = value;
            #{ actions: [lumi_write(attr, "bool", if value { 1 } else { 0 })], state: state }
        },
        convert_get: |key, meta| [lumi_read(attr)],
    }
}

device(#{
    zigbee_model: ["lumi.plug.maeu01"],
    model: "SP-EUC01",
    vendor: "Aqara",
    description: "Smart plug EU",
    ota: true,
    device_type: "Router",
    extend: [lumi::manu_specific_cluster()],

    exposes: [
        e::switch_(),
        e::power(),
        e::energy(),
        e::power_outage_memory(),
        e::voltage(),
        e::current(),
        e::device_temperature().with_description("Device temperature (polled every 30 min)"),
        e::consumer_connected(),
        e::led_disabled_night(),
        e::overload_protection(100, 2300),
        e::auto_off(20),
        e::button_lock(),
    ],

    from_zigbee: [
        fz::on_off(),
        #{ cluster: "genBasic", types: ["attributeReport", "readResponse"], convert: |msg, meta| lumi_attributes(msg.data) },
        fz::electrical_measurement(),
        fz::metering(),
        #{ cluster: "manuSpecificLumi", types: ["attributeReport", "readResponse"], convert: |msg, meta| lumi_attributes(msg.data) },
        #{ cluster: "genAnalogInput", types: ["attributeReport", "readResponse"], convert: |msg, meta| #{ power: msg.data.presentValue } },
        fz::device_temperature(),
    ],

    to_zigbee: [
        tz::on_off(),
        lumi_bool_setting("power_outage_memory", 0x0201),
        lumi_bool_setting("led_disabled_night", 0x0203),
        #{
            key: ["overload_protection"],
            convert_set: |key, value, meta| #{
                actions: [lumi_write(0x020b, "single", value)],
                state: #{ overload_protection: value },
            },
            convert_get: |key, meta| [lumi_read(0x020b)],
        },
        #{
            key: ["auto_off"],
            convert_set: |key, value, meta| {
                let payload = if value { [0xaa, 0x80, 0x05, 0xd1, 0x47, 0x00, 0x02, 0x10, 0x01] }
                              else { [0xaa, 0x80, 0x05, 0xd1, 0x47, 0x01, 0x02, 0x10, 0x00] };
                #{
                    actions: [
                        lumi_write(0x0202, "bool", if value { 1 } else { 0 }),
                        zcl::write("genBasic", 0xfff0, "octet_str", payload, #{ manufacturer_code: lumi::MANUFACTURER_CODE }),
                    ],
                    state: #{ auto_off: value },
                }
            },
            convert_get: |key, meta| [lumi_read(0x0202)],
        },
        #{
            key: ["button_lock"],
            convert_set: |key, value, meta| #{
                actions: [lumi_write(0x0200, "uint8", if value == "ON" { 0 } else { 1 })],
                state: #{ button_lock: value },
            },
            convert_get: |key, meta| [lumi_read(0x0200)],
        },
    ],

    configure: [
        // lumiSetEventMode
        zcl::write("manuSpecificLumi", "mode", "uint8", 1, #{ manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
        zcl::bind("genOnOff"),
        zcl::report("genOnOff", "onOff", 0, 3600, 0),
        zcl::bind("haElectricalMeasurement"),
        zcl::read("haElectricalMeasurement", ["acPowerMultiplier", "acPowerDivisor"]),
        zcl::bind("seMetering"),
        zcl::read("seMetering", ["multiplier", "divisor"]),
        zcl::report("seMetering", "currentSummDelivered", 5, 3600, 0),
    ],

    // The device does not report its temperature, poll it every 30 minutes (m.poll).
    poll: #{ interval: 30 * 60, actions: [zcl::read("genDeviceTempCfg", ["currentTemperature"])] },
});
