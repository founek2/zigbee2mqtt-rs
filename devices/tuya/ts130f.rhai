// Tuya TS130F — Curtain/blind switch
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS130F"). The exposes
// depend on the manufacturer (`tuya::ts130f()`); `_TZ3000_yruungrl` (Nous B4Z) gets the stale
// position correction of herdsman's local TS130F converters.

device(#{
    zigbee_model: ["TS130F"],
    model: "TS130F",
    vendor: "Tuya",
    description: "Curtain/blind switch",
    white_label: [
        #{ vendor: "BSEED", model: "EC-GL86ZPCRS31", description: "Curtain/blind switch", fingerprint: [#{ manufacturer_name: "_TZ3000_bs93npae" }] },
        #{ vendor: "BSEED", model: "S-PC86ZPCS11B", description: "Curtain/blind switch", fingerprint: [#{ manufacturer_name: "_TZ3000_dojqjapa" }] },
        #{ vendor: "Danor", model: "SK-Z802C-US", description: "Smart curtain/shutter switch", fingerprint: [#{ manufacturer_name: "_TZ3000_8h7wgocw" }] },
        #{ vendor: "LoraTap", model: "SC400" },
        #{ vendor: "LoraTap", model: "SC500ZB", description: "Smart curtain/shutter switch", fingerprint: [#{ manufacturer_name: "_TZ3000_e3vhyirx" }, #{ manufacturer_name: "_TZ3000_femsaaua" }] },
        #{ vendor: "LoraTap", model: "SC500ZB-v4", description: "Smart curtain/shutter switch", fingerprint: [#{ manufacturer_name: "_TZ3000_5iixzdo7" }] },
        #{ vendor: "Moes", model: "ZM-108-M", description: "Smart curtain switch module", fingerprint: [#{ manufacturer_name: "_TZ3210_mldzab8w" }] },
        #{ vendor: "Nous", model: "B4Z", description: "Curtain switch", fingerprint: [#{ manufacturer_name: "_TZ3000_yruungrl" }] },
        #{ vendor: "Nous", model: "L12Z", description: "Smart Zigbee Curtain Module L12Z", fingerprint: [#{ manufacturer_name: "_TZ3000_jwv3cwak" }] },
        #{ vendor: "Zemismart", model: "ZN-LC1E", description: "Smart curtain/shutter switch", fingerprint: [#{ manufacturer_name: "_TZ3000_74hsp7qy" }] },
        #{ vendor: "Girier", model: "TS130F_GIRIER", description: "Smart curtain switch", fingerprint: [#{ manufacturer_name: "_TZ3210_dwytrmda" }, #{ manufacturer_name: "_TZ3210_jrhczaaa" }] },
        #{ vendor: "Zemismart", model: "TS130F_ZEMISMART", description: "Smart curtain wall switch", fingerprint: [#{ manufacturer_name: "_TZ3000_vw8pawxa" }] },
        #{ vendor: "QA", model: "QACZ1", description: "Smart curtain switch", fingerprint: [#{ manufacturer_name: "_TZ3210_xbpt8ewc" }] },
    ],

    from_zigbee: [
        tuya::fz_ts130f_cover_position(#{ cover_inverted: true }),
        tuya::fz_indicator_mode(),
        tuya::fz_cover_options(),
        tuya::fz_backlight_mode_off_on(),
        tuya::fz_switch_type_curtain(),
    ],
    to_zigbee: [
        tz::cover_state(),
        tuya::tz_ts130f_cover_position(#{ cover_inverted: true }),
        tuya::tz_cover_calibration(),
        tuya::tz_cover_reversal(),
        tuya::tz_backlight_indicator_mode_2(),
        tuya::tz_backlight_indicator_mode_1(),
        tuya::tz_switch_type_curtain(),
    ],

    extend: [
        tuya::base(),
        tuya::ts130f(),
    ],
});
