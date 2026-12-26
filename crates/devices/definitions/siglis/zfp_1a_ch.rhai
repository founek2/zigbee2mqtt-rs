// Siglis ZFP-1A-CH — zigfred plus smart in-wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/siglis.ts, "ZFP-1A-CH").
// The front surface LED (l1), four dimmers (l2 to l5) and two covers (l6, l7) are exposed when
// configure found them enabled, or as the options say (base module `local`).

import "local";

fn dimmers() { [["dimmer_1", "l2", 7], ["dimmer_2", "l3", 8], ["dimmer_3", "l4", 9], ["dimmer_4", "l5", 10]] }

fn covers() { [["cover_1", "l6", 11], ["cover_2", "l7", 12]] }

device(#{
    zigbee_model: ["zigfred plus"],
    model: "ZFP-1A-CH",
    vendor: "Siglis",
    description: "zigfred plus smart in-wall switch",
    endpoints: #{ l1: 5, l2: 7, l3: 8, l4: 9, l5: 10, l6: 11, l7: 12 },
    multi_endpoint: true,

    options: [
        local::option_enum("front_surface_enabled", "Front Surface LED enabled"),
        local::option_enum("dimmer_1_enabled", "Dimmer 1 enabled"),
        local::option_enum("dimmer_1_dimming_enabled", "Dimmer 1 dimmable"),
        local::option_enum("dimmer_2_enabled", "Dimmer 2 enabled"),
        local::option_enum("dimmer_2_dimming_enabled", "Dimmer 2 dimmable"),
        local::option_enum("dimmer_3_enabled", "Dimmer 3 enabled"),
        local::option_enum("dimmer_3_dimming_enabled", "Dimmer 3 dimmable"),
        local::option_enum("dimmer_4_enabled", "Dimmer 4 enabled"),
        local::option_enum("dimmer_4_dimming_enabled", "Dimmer 4 dimmable"),
        local::option_enum("cover_1_enabled", "Cover 1 enabled"),
        local::option_enum("cover_1_tilt_enabled", "Cover 1 tiltable"),
        local::option_enum("cover_2_enabled", "Cover 2 enabled"),
        local::option_enum("cover_2_tilt_enabled", "Cover 2 tiltable"),
    ],

    exposes: |device, options| {
        let exposes = [local::button_exposes()];
        if local::check_option(device, options, "front_surface_enabled") { exposes.push(local::front_surface_expose()); }
        for d in dimmers() {
            if local::check_option(device, options, `${d[0]}_enabled`) { exposes.push(local::dimmer_expose(device, options, d[0], d[1])); }
        }
        for c in covers() {
            if local::check_option(device, options, `${c[0]}_enabled`) { exposes.push(local::cover_expose(device, options, c[0], c[1])); }
        }
        exposes
    },

    from_zigbee: [
        local::fz_button_event(),
        fz::color_colortemp(),
        fz::on_off(),
        fz::brightness(),
        fz::level_config(),
        fz::power_on_behavior(),
        fz::cover_position_tilt(),
    ],
    to_zigbee: [tz::light_color(), tz::ignore("transition"), tz::ignore("rate"), tz::light_brightness_move(), tz::light_brightness_step(), tz::level_config(), tz::power_on_behavior(), tz::light_hue_saturation_move(), tz::light_hue_saturation_step(), tz::light_color_options(), tz::light_color_mode(), local::tz_cover_and_light()],

    extend: [
        local::cluster(),
    ],

    configure: [
        local::configure_front_surface(),
        local::read_enabled(7, "dimmer_1_enabled", local::bind_light(7, ["genOnOff", "genLevelCtrl"], true)),
        zcl::set_device_meta("dimmer_1_dimming_enabled", true),
        local::read_enabled(8, "dimmer_2_enabled", local::bind_light(8, ["genOnOff", "genLevelCtrl"], true)),
        zcl::set_device_meta("dimmer_2_dimming_enabled", true),
        local::read_enabled(9, "dimmer_3_enabled", local::bind_light(9, ["genOnOff", "genLevelCtrl"], true)),
        zcl::set_device_meta("dimmer_3_dimming_enabled", true),
        local::read_enabled(10, "dimmer_4_enabled", local::bind_light(10, ["genOnOff", "genLevelCtrl"], true)),
        zcl::set_device_meta("dimmer_4_dimming_enabled", true),
        local::configure_cover(11, "cover_1"),
        local::configure_cover(12, "cover_2"),
    ],
});
