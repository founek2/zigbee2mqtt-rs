// Tuya TS0201 — Temperature & humidity sensor with display
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0201").

import "local";

// fzLocal.TS0201_humidity: some report humidity in tenths of the ZCL unit
fn humidity() {
    #{ cluster: "msRelativeHumidity", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           if ["_TZ3210_ncw88jfq", "_TZ3000_ywagc4rj", "_TZ3000_isw9u95y", "_TZ3000_yupc0pb7", "_TZ3000_wol32olt"]
               .contains(meta.device.manufacturer_name) {
               msg.data.measuredValue *= 10;
           }
           fz::humidity().convert(msg, meta)
       } }
}

device(#{
    zigbee_model: ["TS0201", "SNTZ003", "TY0201"],
    model: "TS0201",
    vendor: "Tuya",
    description: "Temperature & humidity sensor with display",
    white_label: [
        #{ vendor: "BlitzWolf", model: "BW-IS4" },
        #{ vendor: "Tuya", model: "TS0201_1", description: "Zigbee 3.0 temperature humidity sensor with display", fingerprint: [#{ manufacturer_name: "_TZ3210_alxkwn0h" }] },
        #{ vendor: "Tuya", model: "ZTH01/ZTH02", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_0s1izerx" }] },
        #{ vendor: "Tuya", model: "ZY-ZTH02", description: "Temperature and humidity sensor - with or without display", fingerprint: [#{ manufacturer_name: "_TZ3000_v1w2k9dd" }, #{ manufacturer_name: "_TZ3000_rdhukkmi" }, #{ manufacturer_name: "Zbeacon" }] },
        #{ vendor: "SEDEA", model: "eTH730", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_lqmvrwa2" }] },
        #{ vendor: "Moes", model: "ZSS-S01-TH", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_f2bw0b6k" }] },
        #{ vendor: "Danfoss", model: "014G2480", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_mxzo5rhf" }] },
        #{ vendor: "Tuya", model: "HS09", description: "Hanging temperature humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_1twfmkcc" }] },
        #{ vendor: "Nedis", model: "ZBSC10WT", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_fie1dpkm" }] },
        #{ vendor: "Tuya", model: "TH09Z", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_isw9u95y" }, #{ manufacturer_name: "_TZ3000_yupc0pb7" }] },
        #{ vendor: "Tuya", model: "ZTH05_1", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_bgsigers" }] },
        #{ vendor: "Tuya", model: "TS0201_2", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZ3000_yujem9ee" }] },
        #{ vendor: "Shenzhen Forever Young Technology", model: "UZ-05T", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "Wing" }] },
    ],
    ota: true,

    exposes: [
        e::battery(),
        e::temperature(),
        e::humidity(),
        e::battery_voltage(),
    ],

    from_zigbee: [local::fz_ts0201_battery(), fz::temperature(), humidity()],

    configure: [
        tuya::configure_magic_packet(),
    ],
});
