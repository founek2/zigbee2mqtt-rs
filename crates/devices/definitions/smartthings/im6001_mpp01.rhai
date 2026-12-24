// SmartThings IM6001-MPP01 — Multipurpose sensor (2018 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "IM6001-MPP01").

import "accelerometer";

device(#{
    zigbee_model: ["multi"],
    model: "IM6001-MPP01",
    vendor: "SmartThings",
    description: "Multipurpose sensor (2018 model)",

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
        fz::battery(),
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
        zcl::write("manuSpecificSamsungAccelerometer", 0, "uint8", 20, #{ manufacturer_code: 0x1241, endpoint: 1 }),
        zcl::write("genPollCtrl", "checkinInterval", "uint32", 14400, #{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 10, 3600, 100, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "acceleration", 10, 3600, 5, #{ manufacturer_code: 0x1241, endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "xAxis", 10, 3600, 5, #{ manufacturer_code: 0x1241, endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "yAxis", 10, 3600, 5, #{ manufacturer_code: 0x1241, endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "zAxis", 10, 3600, 5, #{ manufacturer_code: 0x1241, endpoint: 1 }),
    ],
});
