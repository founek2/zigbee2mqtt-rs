// Nous E2 — Motion sensor
// Port of the zigbee-herdsman-converters definition "TS0202" (src/devices/tuya.ts); E2 is its
// whitelabel identified by the manufacturer name `tuya.whitelabel("Nous", "E2", ..., ["_TZ3000_h4wnrtck"])`.

device(#{
    fingerprint: [#{ model_id: "TS0202", manufacturer_name: "_TZ3000_h4wnrtck" }],
    model: "E2",
    vendor: "Nous",
    description: "Motion sensor",
    from_zigbee: [fz::ias_occupancy_alarm_1(), fz::battery(), fz::ias_occupancy_alarm_1_report()],
    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        // fails for some (Koenkk/zigbee2mqtt#13708)
        zcl::attempt([
            zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
            zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
            zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        ]),
    ],
    // the exposes depend on the manufacturer: _TZ3000_h4wnrtck has the tamper sensor
    exposes: [
        e::binary("occupancy", access::STATE, true, false).with_description("Indicates whether the device detected occupancy"),
        e::binary("battery_low", access::STATE, true, false).with_description("Indicates if the battery of this device is almost empty").with_category("diagnostic"),
        e::numeric("battery", access::STATE).with_unit("%").with_value_min(0).with_value_max(100).with_description("Remaining battery in %, can take up to 24 hours before reported").with_category("diagnostic"),
        e::numeric("voltage", access::STATE).with_unit("mV").with_description("Voltage of the battery in millivolts").with_category("diagnostic"),
        e::binary("tamper", access::STATE, true, false).with_description("Indicates whether the device is tampered"),
    ],
});
