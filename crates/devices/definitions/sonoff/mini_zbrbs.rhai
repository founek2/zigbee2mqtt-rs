// SONOFF MINI-ZBRBS — Zigbee smart roller shutter switch
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
// herdsman's configure read fails on some units / firmware (UNSUP_CLUSTER); like herdsman it is
// only logged.

device(#{
    zigbee_model: ["MINI-ZBRBS"],
    model: "MINI-ZBRBS",
    vendor: "SONOFF",
    description: "Zigbee smart roller shutter switch",
    version: "0.0.1",
    // imageType is shared with SWV-ZFE/ZNE: the model ID tells the images apart
    ota: #{ model_id: "MINI-ZBRBS" },

    extend: [
        sonoff::ewelink_cluster(),
        window_covering(#{ controls: ["lift"], cover_inverted: false }),
        enum_lookup(#{
            name: "motor_travel_calibration_action",
            lookup: [
                ["none", 0], ["start_automatic", 2], ["start_manual", 3], ["clear", 4],
                ["manual_2_fully_opened", 7], ["manual_3_fully_closed", 8],
            ],
            cluster: "customClusterEwelink",
            attribute: "motorTravelCalibrationAction",
            description: "Calibrates the motor stroke, or clears the current one.",
            access: "ALL",
        }),
        enum_lookup(#{
            name: "motor_travel_calibration_status",
            lookup: [["Uncalibrated", 0], ["Calibrated", 1]],
            cluster: "customClusterEwelink",
            attribute: "motorTravelCalibrationStatus",
            description: "The calibration status of the curtain motor's stroke.",
            access: "STATE_GET",
        }),
        enum_lookup(#{
            name: "moving",
            lookup: [["stop", 0], ["forward", 1], ["reverse", 2]],
            cluster: "customClusterEwelink",
            attribute: "motorRunStatus",
            description: "The motor's current operating status, such as forward rotation, reverse rotation, and stop.",
            access: "STATE_GET",
        }),
        sonoff::external_switch_trigger_mode(),
        // featureGates.zbrbs_single_switch_mode
        sonoff::when_firmware(binary(#{
            name: "single_switch_mode",
            cluster: "customClusterEwelink",
            attribute: "singleSwitchMode",
            description: "Single-button pulse mode: both external switch inputs toggle open/close on a short press, and move the curtain until the switch is released on a long press. Only effective while the external trigger mode is pulse.",
            value_on: [true, 1],
            value_off: [false, 0],
            entity_category: "config",
        }), "1.2.0", #{ type: "higher", model_id: "MINI-ZBRBS" }),
    ],

    // `version: "0.0.1"` (re-configure when the definition version changes) isn't supported yet
    configure: [
        zcl::optional(zcl::read("customClusterEwelink", ["radioPower", 0x0016, 0x5012, 0x5013], #{ endpoint: 1 })),
    ],
});
