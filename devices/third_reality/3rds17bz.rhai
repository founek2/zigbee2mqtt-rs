// Third Reality 3RDS17BZ — Door sensor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RDS17BZ").

device(#{
    zigbee_model: ["3RDS17BZ"],
    model: "3RDS17BZ",
    vendor: "Third Reality",
    description: "Door sensor",
    ota: true,

    exposes: [
        e::contact(),
        e::battery_low(),
        e::battery(),
        e::battery_voltage(),
    ],

    from_zigbee: [fz::ias_contact_alarm_1(), fz::battery()],

    extend: [
        custom_cluster("3rDoorSpecialCluster", 65281, #{ "delayOpenAttrId": #{ id: 0, type: 33, manufacturer_code: 4659 } }, #{ manufacturer_code: 4659 }),
        numeric(#{ name: "delay_open", unit: "s", value_min: 0, value_max: 65535, scale: 1, cluster: "3rDoorSpecialCluster", attribute: "delayOpenAttrId", description: "Delay open time", access: "ALL" }),
    ],

    configure: [
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
