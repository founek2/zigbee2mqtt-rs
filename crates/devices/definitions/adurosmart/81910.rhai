// AduroSmart 81910 — ERIA 5-in-1 Multi Contact Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81910").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "CSW_81909", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "CSW_81909", manufacturer_name: "ERIA" },
        #{ model_id: "CSW_81909", manufacturer_name: "AduroSmart Eria" },
    ],
    model: "81910",
    vendor: "AduroSmart",
    description: "ERIA 5-in-1 Multi Contact Sensor",

    extend: local::accelerometer() + [
        battery(#{ percentage_reporting_config: #{ min: 3600, max: 65000, change: 2 } }),
        temperature(#{ reporting: #{ min: 10, max: 3600, change: 100 } }),
        humidity(#{ reporting: #{ min: 10, max: 3600, change: 100 } }),
        ias_zone_alarm(#{ zone_type: "contact", zone_attributes: ["alarm_1"] }),
        bind_cluster(#{ cluster: "ssIasZone", cluster_type: "input" }),
    ],
});
