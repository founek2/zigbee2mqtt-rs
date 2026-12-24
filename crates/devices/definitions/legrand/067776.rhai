// Legrand 067776 — Netatmo wired shutter switch
// Port of the zigbee-herdsman-converters definition (src/devices/legrand.ts, "067776").

import "shutter";

device(#{
    zigbee_model: [" Shutter switch with neutral\u0000\u0000\u0000"],
    model: "067776",
    vendor: "Legrand",
    description: "Netatmo wired shutter switch",
    ota: true,

    exposes: |device, options| [
        shutter::cover(device),
        e::action(["identify", "open", "close", "stop", "moving", "stopped"]),
        e::enum_("identify", access::SET, ["identify"]).with_description("Blinks the built-in LED to make it easier to identify the device").with_category("config"),
        e::binary("led_in_dark", access::ALL, "ON", "OFF").with_description("Enables the built-in LED allowing to see the switch in the dark").with_category("config"),
        e::binary("led_if_on", access::ALL, "ON", "OFF").with_description("Enables the LED on activity").with_category("config"),
        shutter::calibration_mode_expose(false),
    ],

    from_zigbee: [
        fz::cover_position_tilt(),
        fz::identify(),
        legrand::fz_cluster_fc01(),
        shutter::fz_calibration_mode(false),
        shutter::fz_command_cover(),
    ],
    to_zigbee: [
        tz::cover_state(),
        tz::cover_position_tilt(),
        legrand::tz_identify(),
        legrand::tz_led_mode(),
        shutter::tz_calibration_mode(false),
    ],

    extend: [
        legrand::devices_cluster(),
        legrand::closures_window_covering_cluster(),
        custom_cluster("closuresWindowCovering", 258, #{ "tuyaMovingState": #{ id: 61440, type: 48, write: true, max: 255 }, "tuyaCalibration": #{ id: 61441, type: 48, write: true, max: 255 }, "tuyaMotorReversal": #{ id: 61442, type: 48, write: true, max: 255 }, "moesCalibrationTime": #{ id: 61443, type: 33, write: true, max: 65535 }, "tuyaSwitchType": #{ id: 32768, type: 48, write: true, max: 255 } }),
    ],

    configure: shutter::configure(),
});
