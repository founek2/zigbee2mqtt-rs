// Aqara QBCZ11LM — Smart wall outlet
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.ctrl_86plug").
// Generated from herdsman's definition (exposes) and verified with compare.py.

device(#{
    zigbee_model: ["lumi.ctrl_86plug", "lumi.ctrl_86plug.aq1"],
    model: "QBCZ11LM",
    vendor: "Aqara",
    description: "Smart wall outlet",
    ota: true,

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::device_temperature(),
        e::voltage(),
        e::power_outage_memory(),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_basic()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_power_outage_memory(), lumi::tz_power()],

    extend: [lumi::zigbee_ota()],
});
