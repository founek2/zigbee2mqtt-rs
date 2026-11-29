// SONOFF SNZB-03 — Motion sensor
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).

device(#{
    zigbee_model: ["MS01", "MSO1", "SNZB-03", "CK-TLSR8656-SS5-01(7002)"],
    model: "SNZB-03",
    vendor: "SONOFF",
    description: "Motion sensor",
    white_label: [
        #{
            vendor: "eWeLink",
            model: "SNZB-03_eWeLink",
            fingerprint: [
                // SNZB-O3 OUVOPO Wireless Motion Sensor (2023)
                #{ type: "EndDevice", manufacturer_name: "eWeLink", model_id: "SNZB-03",
                   endpoints: [#{ id: 1, profile_id: 260, device_id: 1026, input_clusters: [0, 3, 1280, 1], output_clusters: [3] }] },
                #{ type: "EndDevice", manufacturer_name: "eWeLink", model_id: "SNZB-03",
                   endpoints: [#{ id: 1, profile_id: 260, device_id: 1026, input_clusters: [0, 3, 1, 1280, 32], output_clusters: [25] }] },
            ],
        },
        #{ vendor: "eWeLink", model: "CK-TLSR8656-SS5-01(7002)", fingerprint: [#{ type: "EndDevice", manufacturer_name: "eWeLink", model_id: "CK-TLSR8656-SS5-01(7002)" }] },
    ],
    extend: [
        sonoff::ewelink_battery(),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_1", "battery_low"] }),
    ],
});
