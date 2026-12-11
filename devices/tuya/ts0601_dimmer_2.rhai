// Tuya TS0601_dimmer_2 — 2 gang smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_dimmer_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_fjjbhx9d" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_e3oitdyu" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_gwkapsoq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_zenj4lxv" },
    ],
    model: "TS0601_dimmer_2",
    vendor: "Tuya",
    description: "2 gang smart dimmer",
    white_label: [
        #{ vendor: "Moes", model: "ZS-EUD_2gang" },
        #{ vendor: "Moes", model: "MS-105B" },
        #{ vendor: "Moes", model: "ZS-SR-EUD-2", description: "Star ring smart dimmer switch 2 gangs", fingerprint: [#{ manufacturer_name: "_TZE204_zenj4lxv" }] },
    ],

    extend: [
        tuya::magic_packet(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 1]] }),
        tuya::dp_light(#{ state: #{ dp: 1, type: 1, value_on: ["ON", true], value_off: ["OFF", false], skip: "state_on_and_brightness_present" }, brightness: #{ dp: 2, type: 2, scale: [0, 254, 0, 1000] }, min: #{ dp: 3, type: 2, scale: [0, 254, 0, 1000] }, max: #{ dp: 5, type: 2, scale: [0, 254, 0, 1000] }, endpoint: "l1" }),
        tuya::dp_numeric(#{ name: "countdown", dp: 6, type: 2, expose: e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1), endpoint: "l1" }),
        tuya::dp_light(#{ state: #{ dp: 7, type: 1, value_on: ["ON", true], value_off: ["OFF", false], skip: "state_on_and_brightness_present" }, brightness: #{ dp: 8, type: 2, scale: [0, 254, 0, 1000] }, min: #{ dp: 9, type: 2, scale: [0, 254, 0, 1000] }, max: #{ dp: 11, type: 2, scale: [0, 254, 0, 1000] }, endpoint: "l2" }),
        tuya::dp_numeric(#{ name: "countdown", dp: 12, type: 2, expose: e::numeric("countdown", access::STATE_SET).with_unit("s").with_description("Toggle the device after a set duration (one time action)").with_value_min(0).with_value_max(43200).with_value_step(1), endpoint: "l2" }),
        tuya::dp_enum_lookup(#{ name: "power_on_behavior", lookup: #{ "off": 0, "on": 1, "previous": 2 }, type: 4, expose: e::enum_("power_on_behavior", access::STATE_SET, ["off", "on", "previous"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"), dp: 14 }),
        tuya::dp_enum_lookup(#{ name: "backlight_mode", lookup: #{ "off": 0, "normal": 1, "inverted": 2 }, type: 4, expose: e::enum_("backlight_mode", access::STATE_SET, ["off", "normal", "inverted"]).with_description("Mode of the backlight").with_category("config"), dp: 21 }),
    ],
});
