// Aqara FP1E — Presence sensor
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "FP1E").

device(#{
    zigbee_model: ["lumi.sensor_occupy.agl1"],
    model: "FP1E",
    vendor: "Aqara",
    description: "Presence sensor",
    ota: true,

    exposes: [
        e::device_temperature(),
        e::power_outage_count(false).with_description("Number of power outages (since last pairing)"),
        e::enum_("motion_sensitivity", access::ALL, ["low", "medium", "high"]).with_description("Select motion sensitivity to use.").with_category("config"),
    ],

    from_zigbee: [lumi::fz_specific()],
    to_zigbee: [lumi::tz_motion_sensitivity()],

    extend: [
        lumi::manu_specific_cluster(),
        lumi::zigbee_ota(),
        binary(#{ name: "presence", value_on: [true, 1], value_off: [false, 0], access: "STATE_GET", cluster: "manuSpecificLumi", attribute: #{ id: 322, type: 32 }, description: "Indicates whether the device detected presence" }),
        enum_lookup(#{ name: "movement", lookup: [["unknown_0", 0], ["unknown_1", 1], ["no_presence", 2], ["movement", 3], ["no_movement", 4]], cluster: "manuSpecificLumi", attribute: #{ id: 352, type: 32 }, disable_default_response: true, description: "Is movement detected?", access: "STATE_GET" }),
        numeric(#{ name: "target_distance", cluster: "manuSpecificLumi", attribute: #{ id: 351, type: 35 }, access: "STATE_GET", description: "Distance to the detected target", scale: 100, precision: 2, unit: "m" }),
        numeric(#{ name: "detection_range", cluster: "manuSpecificLumi", attribute: #{ id: 347, type: 35 }, access: "ALL", description: "The device will monitor presence within the detection range", scale: 100, precision: 2, unit: "m", value_min: 0, value_max: 6, value_step: 0.3 }),
        lumi::fp1e_spatial_learning(),
        lumi::fp1e_restart_device(),
        identify(),
        binary(#{ name: "ai_interference_source_selfidentification", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificLumi", attribute: #{ id: 350, type: 32 }, description: "AI interference source self-identification switch, when enabled can identify fans, air conditioners and other interference sources", access: "ALL", manufacturer_code: 4447 }),
        binary(#{ name: "ai_sensitivity_adaptive", value_on: ["ON", 1], value_off: ["OFF", 0], cluster: "manuSpecificLumi", attribute: #{ id: 349, type: 32 }, description: "Adaptive sensitivity switch function.", access: "ALL", manufacturer_code: 4447 }),
    ],

    configure: [
        zcl::read("manuSpecificLumi", [0x010c], #{ manufacturer_code: lumi::MANUFACTURER_CODE, endpoint: 1 }),
    ],
});
