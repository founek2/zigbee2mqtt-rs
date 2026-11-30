// AduroSmart 81822 — ERIA Wireless Contact Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81822").

device(#{
    fingerprint: [
        #{ model_id: "CSW_ADUROLIGHT", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "CSW_ADUROLIGHT", manufacturer_name: "ERIA" },
        #{ model_id: "CSW_ADUROLIGHT", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81822",
    vendor: "AduroSmart",
    description: "ERIA Wireless Contact Sensor",

    extend: [
        battery(#{ percentage_reporting_config: #{ min: 0, max: 60000, change: 1 } }),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"] }),
        bind_cluster(#{ cluster: "ssIasZone", cluster_type: "input" }),
    ],
});
