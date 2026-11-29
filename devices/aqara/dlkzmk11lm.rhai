// Aqara DLKZMK11LM — Single switch module T1 (with neutral), CN
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.n0acn2").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.n0acn2"],
    model: "DLKZMK11LM",
    vendor: "Aqara",
    description: "Single switch module T1 (with neutral), CN",
    ota: true,

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::device_temperature(),
        e::voltage(),
        e::current(),
        e::power_outage_memory(),
        e::led_disabled_night(),
        e::enum_("switch_type", access::ALL, ["toggle", "momentary"]).with_description("Wall switch type"),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_specific()],
    to_zigbee: [tz::on_off(), lumi::tz_power(), lumi::tz_switch_type(), lumi::tz_switch_power_outage_memory(), lumi::tz_led_disabled_night()],

    extend: [lumi::zigbee_ota(), force_power_source("Mains (single phase)")],

    configure: [
        zcl::write("manuSpecificLumi", 0x0009, "uint8", 1, #{ endpoint: 1, manufacturer_code: lumi::MANUFACTURER_CODE, disable_response: true }),
    ],
});
