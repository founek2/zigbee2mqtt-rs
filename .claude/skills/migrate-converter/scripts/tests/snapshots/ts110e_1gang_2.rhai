// Tuya TS110E_1gang_2 — 1 channel dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS110E_1gang_2").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_ngqk6jia" },
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_weaqkhab" },
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_k1msuvg6" },
        #{ model_id: "TS110E", manufacturer_name: "_TZ3210_o235agwx" },
    ],
    model: "TS110E_1gang_2",
    vendor: "Tuya",
    description: "1 channel dimmer",
    white_label: [
        #{ vendor: "Lonsonho", model: "QS-Zigbee-D02-TRIAC-L_1", description: "1 channel dimmer", fingerprint: [#{ manufacturer_name: "_TZ3210_weaqkhab" }] },
        #{ vendor: "Lonsonho", model: "QS-Zigbee-D02-TRIAC-LN_1", description: "1 channel dimmer", fingerprint: [#{ manufacturer_name: "_TZ3210_ngqk6jia" }] },
    ],
    ota: true,

    exposes: |device, options| {
        let exposes = [
            e::light().with_brightness().with_min_brightness().with_max_brightness(),
        ];
        if device.manufacturer_name == "_TZ3210_ngqk6jia" {
            exposes += [
                tuya::exposes::light_type().with_access(access::ALL),
                e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
                tuya::exposes::countdown().with_value_step(30),
            ];
        } else if device.manufacturer_name == "_TZ3210_k1msuvg6" {
            exposes += [
                tuya::exposes::switch_type(),
                e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
                tuya::exposes::countdown(),
            ];
        } else {
            exposes += [
                tuya::exposes::light_type().with_access(access::ALL),
                e::enum_("power_on_behavior", access::ALL, ["off", "previous", "on"]).with_label("Power-on behavior").with_description("Controls the behavior when the device is powered on after power loss").with_category("config"),
                tuya::exposes::countdown(),
            ];
        }
        exposes
    },

    from_zigbee: [tuya::fz_ts110e(), tuya::fz_ts110e_light_type(), tuya::fz_power_on_behavior_1(), fz::on_off()],
    to_zigbee: [tuya::tz_ts110e_onoff_brightness(), tuya::tz_ts110e_options(), tuya::tz_power_on_behavior_1(), tz::light_brightness_move(), local::tz_ts110e_countdown()],

    extend: [
        tuya::base(),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
        zcl::bind("genLevelCtrl", #{ endpoint: 1 }),
        reporting::on_off(#{ endpoint: 1 }),
    ],
});
