// Xiaomi ZNCZ02LM — Mi smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug").
// fz.ignore_occupancy_report / ignore_illuminance_report only drop messages and are left out.

device(#{
    zigbee_model: ["lumi.plug"],
    model: "ZNCZ02LM",
    vendor: "Xiaomi",
    description: "Mi smart plug",
    ota: true,

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::device_temperature(),
        e::power_outage_memory(),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_basic()],
    to_zigbee: [tz::on_off(), lumi::tz_switch_power_outage_memory(), lumi::tz_power()],

    extend: [lumi::zigbee_ota()],
});
