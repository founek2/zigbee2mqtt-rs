// Custom devices (DiY) ZeeFlora — Flower sensor with rechargeable battery
// Port of the zigbee-herdsman-converters definition (src/devices/custom_devices_diy.ts, "ZeeFlora").

device(#{
    zigbee_model: ["ZeeFlora"],
    model: "ZeeFlora",
    vendor: "Custom devices (DiY)",
    description: "Flower sensor with rechargeable battery",
    multi_endpoint: true,

    exposes: [
        e::numeric("soil_moisture", access::STATE).with_unit("%").with_description("Measured soil moisture value"),
        e::battery(),
        e::temperature(),
    ],

    from_zigbee: [fz::temperature(), fz::soil_moisture(), fz::battery()],

    extend: [
        illuminance(),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("msSoilMoisture", #{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::temperature(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
        reporting::soil_moisture(#{ endpoint: 1, min: 0, max: 3600, change: 0 }),
    ],
});
