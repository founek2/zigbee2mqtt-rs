// Tuya TS0004_fan_light_switch — Fan and light controller with 3 speeds
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0004_fan_light_switch").

// fzLocal.TS0004_backlight_mode
fn backlight_from_zigbee() {
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           let mode = msg.data.tuyaBacklightMode;
           if mode == () { return (); }
           // lookup[value]: undefined (left out) for other values
           let backlight = switch mode { 0 => "red_when_on", 1 => "pink_when_on", 2 => "red_on_blue_off", 3 => "pink_on_blue_off" };
           if backlight == () { #{} } else { #{ backlight_mode: backlight } }
       } }
}

// tzLocal.TS0004_backlight_mode
fn backlight_to_zigbee() {
    #{ key: ["backlight_mode"],
       convert_set: |key, value, meta| {
           let mode = get_from_lookup(value, [["red_when_on", 0], ["pink_when_on", 1], ["red_on_blue_off", 2], ["pink_on_blue_off", 3]]);
           #{ actions: [zcl::write("genOnOff", "tuyaBacklightMode", "enum8", mode)], state: #{ backlight_mode: value } }
       } }
}

device(#{
    fingerprint: [
        #{ model_id: "TS0004", manufacturer_name: "_TZ3000_ncb6mkx8" },
    ],
    model: "TS0004_fan_light_switch",
    vendor: "Tuya",
    description: "Fan and light controller with 3 speeds",
    endpoints: #{ lights: 1, high: 2, low: 3, medium: 4 },
    multi_endpoint: true,

    exposes: [
        e::switch_().with_description("Light control").with_endpoint("lights"),
        e::switch_().with_description("Fan speed: low").with_endpoint("low"),
        e::switch_().with_description("Fan speed: medium").with_endpoint("medium"),
        e::switch_().with_description("Fan speed: high").with_endpoint("high"),
        e::enum_("backlight_mode", access::ALL, ["red_when_on", "pink_when_on", "red_on_blue_off", "pink_on_blue_off"]).with_description("Backlight color mode"),
    ],

    from_zigbee: [fz::on_off(), backlight_from_zigbee()],
    to_zigbee: [tz::on_off(), backlight_to_zigbee()],

    extend: [
        tuya::base(),
    ],

    configure: [
        zcl::optional(zcl::read("genBasic", ["manufacturerName", "zclVersion", "appVersion", "modelId", "powerSource", 0xfffe])),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genOnOff", #{ endpoint: 2 }),
        zcl::bind("genOnOff", #{ endpoint: 3 }),
        zcl::bind("genOnOff", #{ endpoint: 4 }),
    ],
});
