// Aqara SSM-U01 — Single switch module T1 (with neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.n0agl1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.n0agl1"],
    model: "SSM-U01",
    vendor: "Aqara",
    description: "Single switch module T1 (with neutral)",
    ota: true,
    device_type: "Router",

    exposes: [
        e::switch_(),
        e::energy(),
        e::power(),
        e::device_temperature(),
        e::power_outage_memory(),
        e::power_outage_count(),
        e::enum_("switch_type", access::ALL, ["toggle", "momentary"]).with_description("Wall switch type"),
        e::voltage(),
        e::current(),
    ],

    from_zigbee: [fz::on_off(), fz::device_temperature(), lumi::fz_specific(), lumi::fz_power()],
    to_zigbee: [lumi::tz_switch_type(), tz::on_off(), lumi::tz_switch_power_outage_memory(), lumi::tz_led_disabled_night()],

    extend: [lumi::zigbee_ota(), force_power_source("Mains (single phase)")],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genDeviceTempCfg", #{ endpoint: 1 }),
        zcl::report("genOnOff", "onOff", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genDeviceTempCfg", "currentTemperature", 300, 3600, 1, #{ endpoint: 1 }),
    ],
});
