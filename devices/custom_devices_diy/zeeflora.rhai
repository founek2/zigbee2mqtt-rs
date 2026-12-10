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
        zcl::report("genPowerCfg", "batteryVoltage", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("msSoilMoisture", "measuredValue", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
