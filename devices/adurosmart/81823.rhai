// AduroSmart 81823 — ERIA Wireless Motion Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81823").

device(#{
    fingerprint: [
        #{ model_id: "VMS_ADUROLIGHT", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81823",
    vendor: "AduroSmart",
    description: "ERIA Wireless Motion Sensor",

    extend: [
        battery(#{ percentage_reporting_config: #{ min: 0, max: 60000, change: 1 } }),
        ias_zone_alarm(#{ zone_type: "occupancy", zone_attributes: ["alarm_2"] }),
        bind_cluster(#{ cluster: "ssIasZone", cluster_type: "input" }),
    ],
});
