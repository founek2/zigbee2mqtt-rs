// Third Reality 3RWK0148Z — Smart watering kit
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RWK0148Z").

device(#{
    zigbee_model: ["3RWK0148Z"],
    model: "3RWK0148Z",
    vendor: "Third Reality",
    description: "Smart watering kit",
    ota: true,

    extend: [
        battery(#{ percentage: true, voltage: true, low_status: true, percentage_reporting: true }),
        on_off(#{ power_on_behavior: false }),
        ias_zone_alarm(#{ zone_type: "generic", zone_attributes: ["alarm_1"], description: "Water shortage warning" }),
        custom_cluster("3rWateringSpecialCluster", 65522, #{ "wateringTimes": #{ id: 0, type: 33 }, "intervalDay": #{ id: 1, type: 32 } }, #{ manufacturer_code: 5127 }),
        numeric(#{ name: "watering_times", cluster: "3rWateringSpecialCluster", attribute: "wateringTimes", value_min: 1, value_max: 1800, unit: "s", description: "watering times", access: "ALL" }),
        numeric(#{ name: "interval_day", cluster: "3rWateringSpecialCluster", attribute: "intervalDay", value_min: 0, value_max: 30, unit: "Day", description: "interval day", access: "ALL" }),
    ],
});
