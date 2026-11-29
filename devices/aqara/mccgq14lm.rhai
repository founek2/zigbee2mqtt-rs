// Aqara MCCGQ14LM — Door and window sensor E1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.magnet.acn001").
// No OTA: herdsman has lumiZigbeeOTA commented out (no image available).

device(#{
    zigbee_model: ["lumi.magnet.acn001"],
    model: "MCCGQ14LM",
    vendor: "Aqara",
    description: "Door and window sensor E1",

    exposes: [e::contact(), e::battery(), e::battery_low(), e::battery_voltage()],

    from_zigbee: [fz::ias_contact_alarm_1(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],

    extend: [quirk_checkin_interval("1_HOUR")],

    configure: [zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 })],
});
