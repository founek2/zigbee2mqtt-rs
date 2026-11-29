// Aqara MCCGQ11LM — Door and window sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.sensor_magnet.aq2"):
// fromZigbee lumi_basic + lumi_contact, meta.battery.voltageToPercentage {min: 2850, max: 3000}.

device(#{
    zigbee_model: ["lumi.sensor_magnet.aq2"],
    model: "MCCGQ11LM",
    vendor: "Aqara",
    description: "Door and window sensor",

    exposes: [
        e::battery(),
        e::contact(),
        e::device_temperature(),
        e::battery_voltage(),
        e::power_outage_count(false),
        e::trigger_count(),
    ],

    from_zigbee: [
        lumi::fz_basic(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }),
        lumi::fz_contact(),
    ],

    extend: [
        quirk_checkin_interval("1_HOUR"),
        force_power_source("Battery"),
        identify(#{ is_sleepy: true }),
    ],
});
