// Aqara ZNDDMK11LM — Smart lightstrip driver
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "lumi.dimmer.rcbac1").
// In rgbw mode only one of color and color_temp is valid and l2 is not; don't control l2 then.

device(#{
    zigbee_model: ["lumi.dimmer.rcbac1"],
    model: "ZNDDMK11LM",
    vendor: "Aqara",
    description: "Smart lightstrip driver",
    ota: true,

    from_zigbee: [lumi::fz_power(), lumi::fz_specific()],
    to_zigbee: [lumi::tz_dimmer_mode(), lumi::tz_switch_power_outage_memory()],
    exposes: [
        e::power(),
        e::energy(),
        e::voltage(),
        e::device_temperature(),
        e::power_outage_memory(),
        e::light().with_brightness().with_color_temp([153, 370]).with_color(["xy"]).with_endpoint("l1"),
        e::light().with_brightness().with_color_temp([153, 370]).with_endpoint("l2"),
        e::enum_("dimmer_mode", access::ALL, ["rgbw", "dual_ct"]).with_description("Switch between rgbw mode or dual color temperature mode"),
    ],

    extend: [
        // `...m.light({colorTemp: {range: undefined}, color: true}).fromZigbee / .toZigbee`
        converters(light(#{ color_temp: #{}, color: true })),
        lumi::manu_specific_cluster(),
        device_endpoints(#{ endpoints: [["l1", 1], ["l2", 2]] }),
        lumi::zigbee_ota(),
    ],
});
