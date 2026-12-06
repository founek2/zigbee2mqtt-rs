// AduroSmart 81915 — ERIA 4-in-1 Multi Motion Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/adurosmart.ts, "81915").

device(#{
    fingerprint: [
        #{ model_id: "VMS_ADUROLIGHT", manufacturer_name: "AduroSmart ERIA" },
        #{ model_id: "VMS_ADUROLIGHT", manufacturer_name: "ERIA" },
    ],
    model: "81915",
    vendor: "AduroSmart",
    description: "ERIA 4-in-1 Multi Motion Sensor",

    extend: [
        battery(#{ percentage_reporting_config: #{ min: 3600, max: 65000, change: 2 } }),
        occupancy(#{ reporting_config: #{ min: 1, max: 3600, change: 0 } }),
        temperature(#{ reporting: #{ min: 10, max: 3600, change: 100 } }),
        humidity(#{ reporting: #{ min: 10, max: 3600, change: 100 } }),
        illuminance(#{ reporting: #{ min: 5, max: 3600, change: 100 } }),
    ],
});
