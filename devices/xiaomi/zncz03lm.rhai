// Xiaomi ZNCZ03LM — Mi smart plug TW
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.mitw01").
// fz.ignore_occupancy_report / ignore_illuminance_report only drop messages and are left out.

device(#{
    zigbee_model: ["lumi.plug.mitw01"],
    model: "ZNCZ03LM",
    vendor: "Xiaomi",
    description: "Mi smart plug TW",

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::device_temperature().with_access(access::STATE),
        e::voltage(),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_basic()],
    to_zigbee: [tz::on_off(), lumi::tz_power()],
});
