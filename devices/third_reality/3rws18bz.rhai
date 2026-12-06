// Third Reality 3RWS18BZ — Water sensor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RWS18BZ").

device(#{
    zigbee_model: ["3RWS18BZ"],
    model: "3RWS18BZ",
    vendor: "Third Reality",
    description: "Water sensor",
    ota: true,

    extend: [
        custom_cluster("3rWaterSensorcluster", 65281, #{ "sirenOnOff": #{ id: 16, type: 32, manufacturer_code: 4659 }, "sirenMinutes": #{ id: 17, type: 32, manufacturer_code: 4659 } }, #{ manufacturer_code: 4659 }),
        on_off(#{ power_on_behavior: false }),
        ias_zone_alarm(#{ zone_type: "water_leak", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(),
        force_power_source("Battery"),
        binary(#{ name: "water_leak_buzzer", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "3rWaterSensorcluster", attribute: "sirenOnOff", description: "Turns the water-leak detection buzzer on or off.", access: "ALL" }),
        numeric(#{ name: "water_leak_buzzer_alarm_mode", unit: "min", value_min: 0, value_max: 255, cluster: "3rWaterSensorcluster", attribute: "sirenMinutes", description: "Sets the buzzers beeping mode for water-leak alerts.(0 = continuous;values = beeping duration (minutes).)", access: "ALL" }),
    ],
});
