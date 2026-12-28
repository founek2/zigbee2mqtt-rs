// Tuya TS0601_temperature_humidity_sensor_2 — Temperature and humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_temperature_humidity_sensor_2").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_yjjdcqsq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_9yapgbuv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_9yapgbuv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_utkemkbs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_utkemkbs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_utkemkbs" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_9yapgbuv" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_upagmta9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_cirvgep4" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_d7lpruvi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_upagmta9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_yjjdcqsq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_jygvp6fk" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_cirvgep4" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_yjjdcqsq" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_d7lpruvi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_hdyjyqjm" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_d7lpruvi" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_upagmta9" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_ksz749x8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_1wnh8bqp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_1wnh8bqp" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_ksz749x8" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_kwi6bbk4" },
    ],
    model: "TS0601_temperature_humidity_sensor_2",
    vendor: "Tuya",
    description: "Temperature and humidity sensor",
    white_label: [
        #{ vendor: "Tuya", model: "ZTH01", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZE200_yjjdcqsq" }, #{ manufacturer_name: "_TZE204_yjjdcqsq" }, #{ manufacturer_name: "_TZE284_yjjdcqsq" }] },
        #{ vendor: "Tuya", model: "SZTH02", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZE200_utkemkbs" }, #{ manufacturer_name: "_TZE204_utkemkbs" }, #{ manufacturer_name: "_TZE284_utkemkbs" }] },
        #{ vendor: "Tuya", model: "ZTH02", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZE200_9yapgbuv" }, #{ manufacturer_name: "_TZE204_9yapgbuv" }, #{ manufacturer_name: "_TZE284_ksz749x8" }] },
        #{ vendor: "Tuya", model: "ZTH05", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZE204_upagmta9" }, #{ manufacturer_name: "_TZE200_upagmta9" }, #{ manufacturer_name: "_TZE284_upagmta9" }] },
        #{ vendor: "Tuya", model: "ZTH08-E", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZE200_cirvgep4" }, #{ manufacturer_name: "_TZE204_cirvgep4" }] },
        #{ vendor: "Tuya", model: "ZTH08", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZE204_d7lpruvi" }, #{ manufacturer_name: "_TZE284_d7lpruvi" }, #{ manufacturer_name: "_TZE284_hdyjyqjm" }] },
        #{ vendor: "Tuya", model: "ZTH13", description: "Temperature and humidity sensor", fingerprint: [#{ manufacturer_name: "_TZE204_kwi6bbk4" }] },
    ],

    exposes: [
        e::temperature(),
        e::humidity(),
        tuya::exposes::battery_state(),
        tuya::exposes::temperature_unit(),
    ],

    extend: [
        tuya::base(#{ query_on_device_announce: true, query_on_configure: true, time_start: "1970" }),
        tuya::datapoints([
            [1, "temperature", "divideBy10"],
            [2, "humidity", "raw"],
            [3, "battery_state", "batteryState"],
            [9, "temperature_unit", "temperatureUnitEnum"],
        ]),
    ],
});
