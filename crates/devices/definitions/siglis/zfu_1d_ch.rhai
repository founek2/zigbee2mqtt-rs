// Siglis ZFU-1D-CH — zigfred uno smart in-wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/siglis.ts, "ZFU-1D-CH").
// The front surface LED (l1), the relay (l2) and the dimmer (l3) are exposed when configure
// found them enabled, or as the options say (base module `local`).

import "local";

device(#{
    zigbee_model: ["zigfred uno"],
    model: "ZFU-1D-CH",
    vendor: "Siglis",
    description: "zigfred uno smart in-wall switch",
    endpoints: #{ l1: 5, l2: 6, l3: 7 },
    multi_endpoint: true,

    options: [
        local::option_enum("front_surface_enabled", "Front Surface LED enabled"),
        local::option_enum("relay_enabled", "Relay enabled"),
        local::option_enum("dimmer_enabled", "Dimmer enabled"),
        local::option_enum("dimmer_dimming_enabled", "Dimmer dimmable"),
    ],

    exposes: |device, options| {
        let exposes = [local::button_exposes()];
        if local::check_option(device, options, "front_surface_enabled") { exposes.push(local::front_surface_expose()); }
        if local::check_option(device, options, "relay_enabled") { exposes.push(e::switch_().with_endpoint("l2")); }
        if local::check_option(device, options, "dimmer_enabled") { exposes.push(local::dimmer_expose(device, options, "dimmer", "l3")); }
        exposes
    },

    from_zigbee: [
        local::fz_button_event(),
        fz::color_colortemp(),
        fz::on_off(),
        fz::brightness(),
        fz::level_config(),
        fz::power_on_behavior(),
    ],
    to_zigbee: [tz::light_onoff_brightness(), tz::light_color(), tz::ignore("transition"), tz::ignore("rate"), tz::light_brightness_move(), tz::light_brightness_step(), tz::level_config(), tz::power_on_behavior(), tz::light_hue_saturation_move(), tz::light_hue_saturation_step(), tz::light_color_options(), tz::light_color_mode()],

    extend: [
        local::cluster(),
    ],

    configure: [
        local::configure_front_surface(),
        local::read_enabled(6, "relay_enabled", local::bind_light(6, ["genOnOff"], false)),
        local::read_enabled(7, "dimmer_enabled", local::bind_light(7, ["genOnOff", "genLevelCtrl"], true)),
        zcl::set_device_meta("dimmer_dimming_enabled", true),
    ],
});
