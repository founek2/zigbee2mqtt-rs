// SmartThings F-MLT-US-2 — Multipurpose sensor (2016 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "F-MLT-US-2").

import "accelerometer";

device(#{
    zigbee_model: ["multiv4"],
    model: "F-MLT-US-2",
    vendor: "SmartThings",
    description: "Multipurpose sensor (2016 model)",

    exposes: [
        e::temperature(),
        e::contact(),
        e::battery_low(),
        e::tamper(),
        e::battery(),
        e::binary("moving", access::STATE, true, false).with_description("Indicates if the device is moving"),
        e::numeric("x_axis", access::STATE).with_description("Accelerometer X value"),
        e::numeric("y_axis", access::STATE).with_description("Accelerometer Y value"),
        e::numeric("z_axis", access::STATE).with_description("Accelerometer Z value"),
    ],

    from_zigbee: [
        fz::temperature(),
        fz::battery(#{ voltage_to_percentage: "3V_1500_2800" }),
        fz::ias_contact_alarm_1(),
        accelerometer::fz_acceleration(),
    ],

    extend: [
        custom_cluster("manuSpecificSamsungAccelerometer", 64514, #{ "motionThresholdMultiplier": #{ id: 0, type: 32, write: true, max: 255 }, "motionThreshold": #{ id: 2, type: 33, write: true, max: 65535 }, "acceleration": #{ id: 16, type: 24, write: true, max: 255 }, "xAxis": #{ id: 18, type: 41, write: true, min: -32768, max: 32767 }, "yAxis": #{ id: 19, type: 41, write: true, min: -32768, max: 32767 }, "zAxis": #{ id: 20, type: 41, write: true, min: -32768, max: 32767 } }, #{ manufacturer_code: 4362 }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("manuSpecificSamsungAccelerometer", #{ endpoint: 1 }),
        zcl::write("manuSpecificSamsungAccelerometer", 0, "uint8", 1, #{ manufacturer_code: 0x110a, endpoint: 1 }),
        zcl::write("manuSpecificSamsungAccelerometer", 2, "uint16", 630, #{ manufacturer_code: 0x110a, endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryVoltage", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryVoltage"], #{ endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "acceleration", 10, 60, 1, #{ manufacturer_code: 0x110a, endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "xAxis", 10, 60, 1, #{ manufacturer_code: 0x110a, endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "yAxis", 10, 60, 1, #{ manufacturer_code: 0x110a, endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "zAxis", 10, 60, 1, #{ manufacturer_code: 0x110a, endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
