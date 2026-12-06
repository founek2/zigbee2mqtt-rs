// Third Reality 3RSMR01067Z — Smart motion sensor R1
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "3RSMR01067Z").

device(#{
    zigbee_model: ["3RSMR01067Z"],
    model: "3RSMR01067Z",
    vendor: "Third Reality",
    description: "Smart motion sensor R1",
    ota: true,

    extend: [
        force_power_source("Battery"),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low"] }),
        battery(#{ voltage: true, percentage_reporting: false }),
        custom_cluster("3rRadarSpecialCluster", 65281, #{ "coolDownTime": #{ id: 1, type: 33, manufacturer_code: 5127 } }, #{ manufacturer_code: 5127 }),
    ],
});
