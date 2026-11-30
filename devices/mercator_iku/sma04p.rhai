// Mercator Ikuü SMA04P — Contact sensor
// Port of the zigbee-herdsman-converters definition (src/devices/mercator.ts, "SMA04P").

device(#{
    fingerprint: [
        #{ model_id: "TS0203", manufacturer_name: "_TZ3000_wbrlnkm9" },
    ],
    model: "SMA04P",
    vendor: "Mercator Ikuü",
    description: "Contact sensor",

    exposes: [
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery(), fz::ias_contact_alarm_1_report()],

    configure: [
        zcl::optional(zcl::bind("genPowerCfg", #{ endpoint: 1 })),
        zcl::optional(zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 })),
        zcl::optional(zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 })),
        zcl::optional(zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 })),
        zcl::optional(zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 })),
    ],
});
