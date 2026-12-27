// Bosch BHI-US — Universal Switch II
// Port of the zigbee-herdsman-converters definition (src/devices/bosch.ts, "BHI-US"):
// fzLocal.bhius_button_press, fzLocal.bhius_config and tzLocal.bhius_config. A released button
// is confirmed to the device (its LEDs show the `led_response` pattern); the converter leaves
// the pattern in the store for the responder, which sends it.

const BUTTON_MAP = [
    ["config_led_top_left_press", 0x10], ["config_led_top_right_press", 0x11],
    ["config_led_bottom_left_press", 0x12], ["config_led_bottom_right_press", 0x13],
    ["config_led_top_left_longpress", 0x20], ["config_led_top_right_longpress", 0x21],
    ["config_led_bottom_left_longpress", 0x22], ["config_led_bottom_right_longpress", 0x23],
];
const BUTTONS = ["top_left", "top_right", "bottom_left", "bottom_right"];
const DEFAULT_RESPONSE = "30ff00000102010001";
const BOSCH = 0x1209;

const SHORT_PRESS = "Specifies LED color (rgb) and pattern on short press as hex string.\n0-2: RGB value (e.g. ffffff = white)\n3: Light position (01=top, 02=bottom, 00=full)\n4-7: Durations for sequence fade-in -> on -> fade-out -> off (e.g. 01020102)\n8: Number of Repetitions (01=1 to ff=255)\nExample: ff1493000104010001";
const LONG_PRESS = "Specifies LED color (rgb) and pattern on long press as hex string.\n0-2: RGB value (e.g. ffffff = white)\n3: Light position (01=top, 02=bottom, 00=full)\n4-7: Durations for sequence fade-in -> on -> fade-out -> off (e.g. 01020102)\n8: Number of Repetitions (01=1 to ff=255)\nExample: ff4200000502050001";
const CONFIRMATION = "Specifies LED color (rgb) and pattern of the confirmation response as hex string.\n0-2: RGB value (e.g. ffffff = white)\n3: Light position (01=top, 02=bottom, 00=full)\n4-7: Durations for sequence fade-in -> on -> fade-out -> off (e.g. 01020102)\n8: Number of Repetitions (01=1 to ff=255)\nExample: 30ff00000102010001";

fn attribute_of(key) {
    for entry in global::BUTTON_MAP {
        if entry[0] == key { return entry[1]; }
    }
    ()
}

// manufacturerOptions of lib/bosch
fn options() {
    #{ manufacturer_code: global::BOSCH, send_policy: "immediate" }
}

// bhius_button_press: [.., sequence, button, long press, duration (2 bytes)]
fn button_press(msg, meta) {
    let data = msg.data.raw;
    let sequence = data.read_uint8(3);
    let button = data.read_uint8(4);
    let long_press = data.read_uint8(5);
    let duration = data.read_uint16_le(6);
    let response = global::DEFAULT_RESPONSE;
    if meta.options.led_response != () {
        if buffer::from_hex(meta.options.led_response).len() != 9 {
            let length = buffer::from_hex(meta.options.led_response).len();
            log_error(`Invalid length of led_response: ${length} (should be 9)`);
        } else {
            response = meta.options.led_response;
        }
    }
    if already_processed(msg, meta, sequence) { return (); }
    if button < 0 || button > 3 {
        log_error(`Received message with unknown command ID ${button}. Data: 0x${data.to_hex()}`);
        return ();
    }
    let name = global::BUTTONS[button];
    let key = `${name}_${msg.endpoint}`;
    let command = if long_press != 0 && duration > 0 {
        if store_get(meta, key) != () { return (); }
        store_put(meta, key, duration);
        "longpress"
    } else {
        store_clear(meta, key);
        // answered by the responder
        store_put(meta, "confirm_" + msg.endpoint, response);
        if long_press != 0 { "longpress_release" } else { "release" }
    };
    #{ action: `button_${name}_${command}` }
}

device(#{
    zigbee_model: ["RBSH-US4BTN-ZB-EU"],
    model: "BHI-US",
    vendor: "Bosch",
    description: "Universal Switch II",

    extend: [
        custom_cluster("boschSpecific", 0xfca1, #{}, #{ manufacturer_code: BOSCH, commands: #{
            confirmButtonPressed: #{ id: 0x0010, parameters: [#{ name: "data", type: "buffer" }] },
            pairingCompleted: #{ id: 0x0012, parameters: [#{ name: "data", type: "buffer" }] },
        } }),
    ],

    from_zigbee: [
        #{ cluster: "boschSpecific", types: ["raw"],
           options: [e::text("led_response", access::ALL).with_label("LED config (confirmation response)").with_description(CONFIRMATION)],
           convert: |msg, meta| button_press(msg, meta) },
        // bhius_config
        #{ cluster: "boschSpecific", types: ["attributeReport", "readResponse"], convert: |msg, meta| {
            let result = #{};
            for entry in global::BUTTON_MAP {
                let value = msg.data[`${entry[1]}`];
                if value != () { result[entry[0]] = value.to_hex(); }
            }
            result
        } },
        fz::battery(),
    ],

    responders: [#{
        cluster: "boschSpecific",
        types: ["raw"],
        respond: |msg, meta| {
            let key = "confirm_" + msg.endpoint;
            let response = store_get(meta, key);
            if response == () { return []; }
            store_clear(meta, key);
            [zcl::optional(zcl::command("boschSpecific", "confirmButtonPressed", #{ data: buffer::from_hex(response) },
                #{ endpoint: msg.endpoint, send_policy: "immediate" }))]
        },
    }],

    to_zigbee: [#{
        key: BUTTON_MAP.map(|entry| entry[0]),
        convert_get: |key, meta| {
            let attribute = attribute_of(key);
            if attribute == () { throw `Unknown key ${key}`; }
            [zcl::read("boschSpecific", [attribute], options())]
        },
        convert_set: |key, value, meta| {
            let attribute = attribute_of(key);
            if attribute == () { return (); }
            let bytes = buffer::from_hex(value);
            if bytes.len() != 9 { throw `Invalid configuration length: ${bytes.len()} (should be 9)`; }
            let state = #{};
            state[key] = value;
            #{ actions: [zcl::write("boschSpecific", attribute, "octet_str", bytes, options())], state: state }
        },
    }],

    configure: [
        // the default LED configuration
        zcl::optional(zcl::read("boschSpecific", [0x0010, 0x0011, 0x0012, 0x0013], options() + #{ endpoint: 1 })),
        zcl::optional(zcl::read("boschSpecific", [0x0020, 0x0021, 0x0022, 0x0023], options() + #{ endpoint: 1 })),
        // read too: 0x0f, looks like a bitmap
        zcl::read("boschSpecific", [0x0024], options() + #{ endpoint: 1 }),
        zcl::command("boschSpecific", "pairingCompleted", #{ data: [0] }, #{ endpoint: 1, send_policy: "immediate" }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("genBasic", #{ endpoint: 1 }),
        zcl::bind("boschSpecific", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        reporting::battery_voltage(#{ endpoint: 1 }),
    ],

    exposes: [
        e::battery_low(),
        e::battery_voltage(),
        e::text("config_led_top_left_press", access::ALL).with_label("LED config (top left short press)").with_description(SHORT_PRESS).with_category("config"),
        e::text("config_led_top_right_press", access::ALL).with_label("LED config (top right short press)").with_description(SHORT_PRESS).with_category("config"),
        e::text("config_led_bottom_left_press", access::ALL).with_label("LED config (bottom left short press)").with_description(SHORT_PRESS).with_category("config"),
        e::text("config_led_bottom_right_press", access::ALL).with_label("LED config (bottom right short press)").with_description(SHORT_PRESS).with_category("config"),
        e::text("config_led_top_left_longpress", access::ALL).with_label("LED config (top left long press)").with_description(LONG_PRESS).with_category("config"),
        e::text("config_led_top_right_longpress", access::ALL).with_label("LED config (top right long press)").with_description(LONG_PRESS).with_category("config"),
        e::text("config_led_bottom_left_longpress", access::ALL).with_label("LED config (bottom left long press)").with_description(LONG_PRESS).with_category("config"),
        e::text("config_led_bottom_right_longpress", access::ALL).with_label("LED config (bottom right long press)").with_description(LONG_PRESS).with_category("config"),
        e::action([
            "button_top_left_release", "button_top_right_release", "button_bottom_left_release", "button_bottom_right_release",
            "button_top_left_longpress", "button_top_right_longpress", "button_bottom_left_longpress", "button_bottom_right_longpress",
            "button_top_left_longpress_release", "button_top_right_longpress_release",
            "button_bottom_left_longpress_release", "button_bottom_right_longpress_release",
        ]),
    ],
});
