// Third Reality 3RDTS01056Z — Garage door tilt sensor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RDTS01056Z").

device(#{
    zigbee_model: ["3RDTS01056Z"],
    model: "3RDTS01056Z",
    vendor: "Third Reality",
    description: "Garage door tilt sensor",
    ota: true,

    extend: [
        battery(#{ percentage_reporting: false }),
        force_power_source("Battery"),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1", "battery_low"] }),
        custom_cluster("3rGarageDoorSpecialCluster", 65281, #{ "delayOpenAttrId": #{ id: 0, type: 33, manufacturer_code: 5127 }, "zclCabrationAttrId": #{ id: 3, type: 33, manufacturer_code: 5127 } }, #{ manufacturer_code: 5127 }),
    ],
});
