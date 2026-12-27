// Tuya TS0001_switch_module — 1 gang switch module
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0001_switch_module").

device(#{
    fingerprint: [
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_tqlv4ug4" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3210_tqlv4ug4" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_gjrubzje" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_tygpxwqa" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_4rbqgcuv" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_veu2v775" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_prits6g4" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_xfxpoxe0" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3210_9hbau615" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_afgzktgb" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_qamj2vnn" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_n6fqajob" },
        #{ model_id: "TS0001", manufacturer_name: "_TZ3000_9il3ag1z" },
    ],
    model: "TS0001_switch_module",
    vendor: "Tuya",
    description: "1 gang switch module",
    white_label: [
        #{ vendor: "OXT", model: "SWTZ21" },
        #{ vendor: "Moes", model: "ZM-104-M", description: "1 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_veu2v775" }] },
        #{ vendor: "AVATTO", model: "ZWSM16-1", description: "1 gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_4rbqgcuv" }] },
        #{ vendor: "AVATTO", model: "ZWSM16-DC-1", description: "Smart ZigBee Dry Contact Switch Module", fingerprint: [#{ manufacturer_name: "_TZ3000_n6fqajob" }, #{ manufacturer_name: "_TZ3000_9il3ag1z" }] },
        #{ vendor: "AVATTO", model: "ZBTS60-01", description: "1 gang switch module with backlight", fingerprint: [#{ manufacturer_name: "_TZ3000_xfxpoxe0" }] },
        #{ vendor: "Moes", model: "ZM4LT1", description: "1-gang switch module", fingerprint: [#{ manufacturer_name: "_TZ3000_afgzktgb" }] },
        #{ vendor: "Nous", model: "B6Z", description: "1 gang switch", fingerprint: [#{ manufacturer_name: "_TZ3000_qamj2vnn" }] },
    ],

    extend: [
        tuya::base(),
        tuya::on_off(#{ switch_type: true, on_off_countdown: #{ unless_manufacturer: ["_TZ3000_xfxpoxe0"] }, indicator_mode: #{ unless_manufacturer: ["_TZ3000_xfxpoxe0"] }, power_outage_memory: true, backlight_mode_off_on: #{ if_manufacturer: ["_TZ3000_xfxpoxe0"] }, inching_switch: #{ if_manufacturer: ["_TZ3000_afgzktgb"] } }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::bind("genOnOff", #{ endpoint: 1 }),
    ],
});
