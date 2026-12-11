// easyiot ZB-24GMS02 — Zigbee motion and radar sensor
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-24GMS02").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "ZB-24GMS02", manufacturer_name: "easyiot" },
    ],
    model: "ZB-24GMS02",
    vendor: "easyiot",
    description: "Zigbee motion and radar sensor",

    exposes: [
        e::occupancy(),
        e::numeric("detection_range", access::ALL).with_description("Detection range in meters (0.7 - 10.0, step 0.1)").with_value_min(0.7).with_value_max(10).with_value_step(0.1),
        e::numeric("pir_u2o_delay", access::ALL).with_description("PIR unoccupied to occupied delay in seconds").with_value_min(0).with_value_max(65534),
        e::numeric("ultrasonic_o2u_delay", access::ALL).with_description("Ultrasonic occupied to unoccupied delay in seconds").with_value_min(0).with_value_max(65534),
        e::numeric("ultrasonic_u2o_delay", access::ALL).with_description("Ultrasonic unoccupied to occupied delay in seconds").with_value_min(0).with_value_max(65534),
        e::composite("auto_calibration", "auto_calibration", access::SET).with_description("Start automatic threshold calibration: motion_coef/hold_coef/micro_coef (The threshold generation process takes approximately 90 seconds. The room should remain unoccupied during this time, and the device should not be pointed at moving objects such as curtains or electric fans.)").with_feature(e::numeric("motion_coef", access::SET).with_description("Motion coefficient,defaults:30").with_value_min(10).with_value_max(200)).with_feature(e::numeric("hold_coef", access::SET).with_description("Hold coefficient,defaults:30").with_value_min(10).with_value_max(200)).with_feature(e::numeric("micro_coef", access::SET).with_description("Micro-movement coefficient,defaults:30").with_value_min(10).with_value_max(200)),
        e::numeric("auto_calibration_progress", access::STATE).with_description("Auto-calibration progress (0-100)").with_value_min(0).with_value_max(100),
        e::enum_("work_mode", access::SET, ["pirOnly", "radarOnly", "pirRadarAnd", "occupied_first", "unoccupied_first"]).with_description("Work mode: pirOnly/radarOnly/pirRadarAnd/occupied_first/unoccupied_first"),
    ],

    from_zigbee: [local::fz_radar_calibration(), local::fz_occupancy()],
    to_zigbee: [local::tz_detection_range(), local::tz_work_mode(), local::tz_delay("pir_u2o_delay", 17), local::tz_delay("ultrasonic_o2u_delay", 32), local::tz_delay("ultrasonic_u2o_delay", 33), local::tz_auto_calibration()],

    extend: [
        custom_cluster("occupancySensing", 1030, #{ "occupancy": #{ id: 0, type: 24 }, "occupancySensorMode": #{ id: 65025, type: 48 }, "occupancySensorRange": #{ id: 65026, type: 32 } }),
    ],
});
