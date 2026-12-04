// PushOk Hardware POK002_POK007 — Soil moisture and temperature sensor
// Port of the zigbee-herdsman-converters definition (src/devices/pushok.ts, "POK002_POK007").

device(#{
    zigbee_model: ["POK002", "POK007"],
    model: "POK002_POK007",
    vendor: "PushOk Hardware",
    description: "Soil moisture and temperature sensor",
    ota: true,

    extend: [
        numeric(#{ name: "humidity", cluster: "msRelativeHumidity", attribute: "measuredValue", reporting: false, description: "Measured soil moisture", unit: "%", scale: 100, access: "STATE_GET" }),
        temperature(#{ reporting: false }),
        battery(#{ percentage: true, voltage: true, low_status: false, percentage_reporting: false }),
        numeric(#{ name: "max_moisture", cluster: "genMultistateValue", attribute: "presentValue", description: "Upper limit of soil moisture for this location", unit: "%", access: "ALL", value_min: 1, value_max: 100, value_step: 1, reporting: false }),
    ],
});
