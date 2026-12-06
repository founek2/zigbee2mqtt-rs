// ShinaSystem DSM-300ZB — SiHAS contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "DSM-300ZB").

device(#{
    zigbee_model: ["DSM-300Z"],
    model: "DSM-300ZB",
    vendor: "ShinaSystem",
    description: "SiHAS contact sensor",
    ota: true,

    exposes: [
        e::contact(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery(#{ voltage_to_percentage: "3V_2100" })],

    configure: [
        zcl::bind("ssIasZone", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::read("ssIasZone", ["iasCieAddr", "zoneState", "zoneId"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 30, 21600, 1, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
    ],
});
