// Yandex YNDX_00528 — Motion and illuminance sensor
// Port of the zigbee-herdsman-converters definition (src/devices/yandex.ts, "YNDX_00528").

device(#{
    zigbee_model: ["YNDX-00528"],
    model: "YNDX_00528",
    vendor: "Yandex",
    description: "Motion and illuminance sensor",
    ota: true,

    extend: [
        enum_lookup(#{ name: "sensitivity", lookup: [["low", 0], ["medium", 1], ["high", 2]], cluster: "msOccupancySensing", attribute: #{ id: 61440, type: 48 }, description: "Sensor sensitivity", access: "ALL", manufacturer_code: 4911 }),
        occupancy(),
        illuminance(),
        battery(#{ voltage: true }),
    ],
});
