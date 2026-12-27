// Philips 8719514440937/8719514440999 — Hue Tap dial switch
// Port of the zigbee-herdsman-converters definition (src/devices/philips.ts, "8719514440937/8719514440999").

import "local";

// philips.fz.hue_tap_dial
fn fz_hue_tap_dial() {
    #{ cluster: "manuSpecificPhilips", types: ["commandHueNotification"],
       options: [e::simulated_brightness()],
       convert: |msg, meta| {
           if already_processed(msg, meta) { return (); }
           if msg.data.button == 20 { return dial(msg, meta); }
           let button = local::button_name(msg, #{ "1": "button_1", "2": "button_2", "3": "button_3", "4": "button_4" });
           let type = local::press_type(msg);
           let payload = #{ action: `${button}_${type}` };
           payload += local::press_duration(msg, meta, type, ["hold", "hold_release"]);
           payload
       } }
}

// A turn of the dial, with raw info about it
fn dial(msg, meta) {
    let right = msg.data.unknown3 < 127;
    let direction = if right { "right" } else { "left" };
    let time = if right { msg.data.time } else { 256 - msg.data.time };
    let speed = if time <= 25 { "step" } else if time <= 75 { "slow" } else { "fast" };
    let payload = #{ action: `dial_rotate_${direction}_${speed}`, action_time: time, action_direction: direction };
    switch msg.data.type {
        1 => { payload.action_type = "step"; }
        2 => { payload.action_type = "rotate"; }
    }
    if js_truthy(meta.options.simulated_brightness) {
        payload.brightness = local::simulated_brightness(msg, meta, right).brightness;
    }
    payload
}

device(#{
    zigbee_model: ["RDM002"],
    model: "8719514440937/8719514440999",
    vendor: "Philips",
    description: "Hue Tap dial switch",
    ota: true,

    exposes: [
        e::battery(),
        e::action(["button_1_press", "button_1_press_release", "button_1_hold", "button_1_hold_release", "button_2_press", "button_2_press_release", "button_2_hold", "button_2_hold_release", "button_3_press", "button_3_press_release", "button_3_hold", "button_3_hold_release", "button_4_press", "button_4_press_release", "button_4_hold", "button_4_hold_release", "dial_rotate_left_step", "dial_rotate_left_slow", "dial_rotate_left_fast", "dial_rotate_right_step", "dial_rotate_right_slow", "dial_rotate_right_fast", "brightness_step_up", "brightness_step_down"]),
        e::enum_("action_direction", access::STATE, ["right", "left"]).with_description("Direction in which the dial was turned"),
        e::enum_("action_type", access::STATE, ["step", "rotate"]).with_description("Type of the rotation, value in the first message is `step` and in the next messages value is `rotate`"),
        e::numeric("action_time", access::STATE).with_description("value in seconds representing the amount of time the last action took").with_value_min(0).with_value_max(255),
        e::numeric("brightness", access::STATE).with_description("Raw rotation state value of the dial which represents brightness from 0-255").with_value_min(0).with_value_max(255),
        e::numeric("action_step_size", access::STATE).with_description("amount of steps the last action took on the dial exposed as a posive value from 0-255").with_value_min(0).with_value_max(255),
    ],

    from_zigbee: [
        fz_hue_tap_dial(),
        fz::battery(),
        fz::command_step(),
    ],

    extend: [
        local::philips_cluster(),
    ],

    configure: [
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        zcl::bind("manuSpecificPhilips", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::write("genBasic", 49, "bitmap16", 11, #{ manufacturer_code: 0x100b, endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
    ],
});
