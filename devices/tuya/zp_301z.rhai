// Arteco ZP-301Z — PIR motion sensor light with night light function
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "ZP-301Z").

device(#{
    fingerprint: [
        #{ model_id: "ZP-301Z", manufacturer_name: "_TZE284_d4h8j2n6" },
        #{ model_id: "ZP-301Z", manufacturer_name: "B3876M9" },
    ],
    model: "ZP-301Z",
    vendor: "Arteco",
    description: "PIR motion sensor light with night light function",

    exposes: [
        e::binary("presence", access::STATE, true, false).with_description("Human presence detected"),
        e::numeric("battery_value", access::STATE).with_unit("%").with_description("battery value in %"),
        e::illuminance(),
        e::numeric("brightness_value", access::STATE_SET).with_unit("%").with_description("When the light brightness is activated after the lights are turned on").with_value_min(5).with_value_max(100).with_value_step(1),
        e::numeric("presence_time", access::STATE_SET).with_unit("s").with_description("How long to wait before turning on the lights after detecting a person and meeting the light conditions").with_value_min(0).with_value_max(60).with_value_step(1),
        e::numeric("presence_delay", access::STATE_SET).with_unit("s").with_description("How long after no one is detected will the lights turn off").with_value_min(5).with_value_max(120).with_value_step(1),
        e::numeric("illuminance_trigger", access::STATE_SET).with_description("Detection is only allowed when the illuminance is less than the current value.").with_value_min(0).with_value_max(10000).with_value_step(1),
        e::numeric("detection_cycle", access::STATE_SET).with_unit("s").with_description("How often is the battery level and illuminance detected").with_value_min(10).with_value_max(1200).with_value_step(5),
    ],

    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "presence", "trueFalse1"],
            [14, "battery_value", "raw"],
            [20, "illuminance", "raw"],
            [100, "brightness_value", "raw"],
            [101, "illuminance_trigger", "raw"],
            [102, "presence_time", "raw"],
            [103, "presence_delay", "raw"],
            [104, "detection_cycle", "raw"],
        ]),
    ],
});
