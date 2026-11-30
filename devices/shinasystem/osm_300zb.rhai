// ShinaSystem OSM-300ZB — SiHAS Motion Sensor
// Port of the zigbee-herdsman-converters definition (src/devices/shinasystem.ts, "OSM-300ZB").

device(#{
    zigbee_model: ["OSM-300Z"],
    model: "OSM-300ZB",
    vendor: "ShinaSystem",
    description: "SiHAS Motion Sensor",
    ota: true,

    extend: [
        occupancy(),
        battery(#{ voltage_to_percentage: #{ min: 2100, max: 3000 }, voltage: true, voltage_reporting: true, percentage_reporting: false }),
    ],
});
