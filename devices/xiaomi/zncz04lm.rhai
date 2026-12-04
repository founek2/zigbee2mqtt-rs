// Xiaomi ZNCZ04LM — Mi smart plug EU
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.plug.mmeu01").
// fz.ignore_occupancy_report / ignore_illuminance_report only drop messages and are left out.

device(#{
    zigbee_model: ["lumi.plug.mmeu01"],
    model: "ZNCZ04LM",
    vendor: "Xiaomi",
    description: "Mi smart plug EU",
    ota: true,

    exposes: [
        e::switch_(),
        e::power().with_access(access::STATE_GET),
        e::energy(),
        e::device_temperature().with_access(access::STATE),
        e::voltage(),
        e::current(),
        e::consumer_connected(),
        e::led_disabled_night(),
        e::power_outage_memory(),
        e::auto_off(20),
        e::overload_protection(100, 2300),
    ],

    from_zigbee: [fz::on_off(), lumi::fz_power(), lumi::fz_specific()],
    to_zigbee: [
        tz::on_off(),
        lumi::tz_power(),
        lumi::tz_switch_power_outage_memory(),
        lumi::tz_auto_off(),
        lumi::tz_led_disabled_night(),
        lumi::tz_overload_protection(),
    ],

    extend: [lumi::zigbee_ota()],
});
