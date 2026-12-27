// Tuya TS011F_plug_3 — Smart plug (with power monitoring by polling)
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS011F_plug_3").

device(#{
    fingerprint: [
        #{ model_id: "TS011F", app_version: 192, manufacturer_name: "_TZ3000_2uollq9d", priority: -1 },
        #{ model_id: "TS011F", app_version: 160, priority: -1 },
        #{ model_id: "TS011F", app_version: 100, priority: -1 },
        #{ model_id: "TS011F", app_version: 69, priority: -1 },
        #{ model_id: "TS011F", app_version: 68, priority: -1 },
        #{ model_id: "TS011F", app_version: 67, manufacturer_name: "_TZ3000_9ni6xxld", priority: -1 },
        #{ model_id: "TS011F", app_version: 65, priority: -1 },
        #{ model_id: "TS011F", app_version: 64, priority: -1 },
        #{ model_id: "TS011F", sw_build_id: "1.0.5\u0000", manufacturer_name: "_TZ3000_cehuw1lw", priority: -1 },
    ],
    model: "TS011F_plug_3",
    vendor: "Tuya",
    description: "Smart plug (with power monitoring by polling)",
    white_label: [
        #{ vendor: "VIKEFON", model: "TS011F" },
        #{ vendor: "BlitzWolf", model: "BW-SHP15" },
        #{ vendor: "AVATTO", model: "MIUCOT10Z" },
        #{ vendor: "NEO", model: "PLUG-001SPB2" },
        #{ vendor: "BSEED", model: "TS011F_plug_3_1", description: "Wall-mounted electrical EU/FR/UK socket with power monitoring", fingerprint: [#{ manufacturer_name: "_TZ3000_2uollq9d" }] },
        #{ vendor: "Nous", model: "A6Z_polling", description: "Outdoor smart socket", fingerprint: [#{ manufacturer_name: "_TZ3000_266azbg3" }] },
        #{ vendor: "Girier", model: "JR-ZPM03", description: "Smart Plug", fingerprint: [#{ manufacturer_name: "_TZ3000_okaz9tjs" }] },
        #{ vendor: "OURTOP", model: "ATMS1603AZ", description: "Smart energy meter", fingerprint: [#{ manufacturer_name: "_TZ3000_9ni6xxld" }] },
    ],
    ota: true,

    extend: [
        tuya::base(),
        tuya::on_off(#{ electrical_measurements: true, power_outage_memory: true, on_off_countdown: true, indicator_mode: true, child_lock: true }),
        tuya::electricity_measurement_poll(#{ metering: #{ any: [#{ app_version: [100, 160, 192] }, #{ sw_build_id: ["1.0.5\u0000"] }] } }),
    ],

    configure: [
        tuya::configure_magic_packet(),
        zcl::save_attributes("haElectricalMeasurement", #{ acCurrentDivisor: 1000, acCurrentMultiplier: 1 }, #{ endpoint: 1 }),
        zcl::save_attributes("seMetering", #{ divisor: 100, multiplier: 1 }, #{ endpoint: 1 }),
        zcl::attach_output_cluster("genOta", #{ endpoint: 1 }),
    ],
});
