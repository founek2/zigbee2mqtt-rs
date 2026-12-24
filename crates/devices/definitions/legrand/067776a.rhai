// Legrand 067776A — Netatmo wired shutter switch with level control (NLLV)
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067776A").

import "shutter";

device(#{
    zigbee_model: [" Shutter SW with level control\u0000"],
    model: "067776A",
    vendor: "Legrand",
    description: "Netatmo wired shutter switch with level control (NLLV)",
    white_label: [
        #{ vendor: "BTicino", model: "K4027C/L4027C/N4027C/NT4027C", description: "Shutter SW with level control", fingerprint: [#{ hardware_version: 9 }, #{ hardware_version: 13 }, #{ hardware_version: 16 }] },
    ],
    ota: true,

    exposes: |device, options| [
        shutter::cover(device),
        e::action(["opening", "closing", "stopped"]),
        e::binary("moving", access::STATE_GET, true, false).with_description("Indicates if the cover is currently moving"),
        e::enum_("identify", access::SET, ["identify"]).with_description("Blinks the built-in LED to make it easier to identify the device").with_category("config"),
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
        shutter::calibration_mode_expose(true),
    ],

    from_zigbee: [
        fz::cover_position_tilt(),
        shutter::fz_cover_moving_state(),
        fz::identify(),
        legrand::fz_cluster_fc01(),
        shutter::fz_calibration_mode(true),
    ],
    to_zigbee: [
        shutter::tz_cover_state_with_moving(),
        shutter::tz_cover_position_with_moving(),
        shutter::tz_cover_moving(),
        legrand::tz_identify(),
        legrand::tz_led_mode(),
        shutter::tz_calibration_mode(true),
    ],

    extend: [
        legrand::devices_cluster(),
        legrand::closures_window_covering_cluster(),
        custom_cluster("closuresWindowCovering", 258, #{ "tuyaMovingState": #{ id: 61440, type: 48, write: true, max: 255 }, "tuyaCalibration": #{ id: 61441, type: 48, write: true, max: 255 }, "tuyaMotorReversal": #{ id: 61442, type: 48, write: true, max: 255 }, "moesCalibrationTime": #{ id: 61443, type: 33, write: true, max: 65535 }, "tuyaSwitchType": #{ id: 32768, type: 48, write: true, max: 255 } }),
    ],

    configure: shutter::configure(),
});
