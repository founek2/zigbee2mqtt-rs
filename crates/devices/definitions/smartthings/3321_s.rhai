// SmartThings 3321-S — Multi Sensor (2015 model)
// Port of the zigbee-herdsman-converters definition (src/devices/smartthings.ts, "3321-S").

import "accelerometer";

device(#{
    zigbee_model: ["3321-S"],
    fingerprint: [
        // The IDs below are from ZHA (zhaquirks/centralite/cl_3321S.py, zha-quirks 2.6.0), not in zigbee2mqtt.
        #{ model_id: "3321", manufacturer_name: "CentraLite" },
    ],
    model: "3321-S",
    vendor: "SmartThings",
    description: "Multi Sensor (2015 model)",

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
        fz::ias_contact_alarm_1_report(),
        fz::ias_contact_alarm_1(),
        fz::battery(#{ voltage_to_percentage: "3V_2100" }),
        accelerometer::fz_acceleration(),
    ],

    extend: [
        custom_cluster("manuSpecificSamsungAccelerometer", 64514, #{ "motionThresholdMultiplier": #{ id: 0, type: 32, write: true, max: 255 }, "motionThreshold": #{ id: 2, type: 33, write: true, max: 65535 }, "acceleration": #{ id: 16, type: 24, write: true, max: 255 }, "xAxis": #{ id: 18, type: 41, write: true, min: -32768, max: 32767 }, "yAxis": #{ id: 19, type: 41, write: true, min: -32768, max: 32767 }, "zAxis": #{ id: 20, type: 41, write: true, min: -32768, max: 32767 } }, #{ manufacturer_code: 4362 }),
    ],

    configure: [
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("manuSpecificSamsungAccelerometer", #{ endpoint: 1 }),
        reporting::temperature(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "acceleration", 10, 60, 1, #{ manufacturer_code: 0x104e, endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "xAxis", 10, 60, 1, #{ manufacturer_code: 0x104e, endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "yAxis", 10, 60, 1, #{ manufacturer_code: 0x104e, endpoint: 1 }),
        zcl::report("manuSpecificSamsungAccelerometer", "zAxis", 10, 60, 1, #{ manufacturer_code: 0x104e, endpoint: 1 }),
        zcl::set_power_source("Battery"),
    ],
});
