// Aqara SJCGQ13LM — Water leak sensor E1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.flood.acn001").

device(#{
    zigbee_model: ["lumi.flood.acn001"],
    model: "SJCGQ13LM",
    vendor: "Aqara",
    description: "Water leak sensor E1",
    ota: true,

    exposes: [e::water_leak(), e::battery(), e::battery_low(), e::battery_voltage(), e::device_temperature(), e::power_outage_count(false)],

    from_zigbee: [fz::ias_water_leak_alarm_1(), lumi::fz_specific(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } }), fz::battery(#{ voltage_to_percentage: #{ min: 2850, max: 3000 } })],

    extend: [quirk_checkin_interval("1_HOUR"), lumi::zigbee_ota()],

    configure: [zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 })],
});
