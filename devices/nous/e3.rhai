// Nous E3 — Door sensor
// Port of the zigbee-herdsman-converters definition "TS0203" (src/devices/tuya.ts); E3 is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "E3", ..., ["_TZ3000_v7chgqso"])`.

device(#{
    fingerprint: [#{ model_id: "TS0203", manufacturer_name: "_TZ3000_v7chgqso" }],
    model: "E3",
    vendor: "Nous",
    description: "Door sensor",
    // the reported battery percentage is usually wrong; the voltage curve matches ZHA
    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery(#{ voltage_to_percentage: "3V_1500_2800" }), fz::ias_contact_alarm_1_report()],
    configure: [
        // fails for some
        zcl::attempt([
            zcl::bind("genPowerCfg", #{ endpoint: 1 }),
            zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
            zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        ]),
    ],
    exposes: [
        e::contact(),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
        e::numeric("voltage", access::STATE).with_unit("mV").with_description("Voltage of the battery in millivolts").with_category("diagnostic"),
        e::binary("tamper", access::STATE, true, false).with_description("Indicates whether the device is tampered"),
        e::binary("battery_low", access::STATE, true, false).with_description("Indicates if the battery of this device is almost empty").with_category("diagnostic"),
    ],
});
