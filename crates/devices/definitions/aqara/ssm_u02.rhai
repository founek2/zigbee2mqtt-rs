// Aqara SSM-U02 — Single switch module T1 (no neutral)
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.switch.l0agl1").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.switch.l0agl1"],
    model: "SSM-U02",
    vendor: "Aqara",
    description: "Single switch module T1 (no neutral)",

    exposes: [
        e::switch_(),
        e::power_outage_memory(),
        e::enum_("switch_type", access::ALL, ["toggle", "momentary"]).with_description("Wall switch type"),
        e::power_outage_count(),
        e::device_temperature(),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_specific()],
    to_zigbee: [lumi::tz_switch_type(), tz::on_off(), lumi::tz_switch_power_outage_memory()],

    extend: [lumi::manu_specific_cluster(), force_power_source("Mains (single phase)")],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
    ],
});
