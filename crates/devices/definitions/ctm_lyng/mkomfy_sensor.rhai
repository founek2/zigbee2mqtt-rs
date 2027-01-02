// CTM Lyng mKomfy_Sensor — mKomfy, stove guard
// Port of the zigbee-herdsman-converters definition (src/devices/ctm.ts, "mKomfy_Sensor").

device(#{
    // "mKomfy Infinity": from ZHA (zhaquirks/ctm/cooktop_guard.py, zha-quirks 2.6.0), not in zigbee2mqtt.
    zigbee_model: ["mKomfy", "mKomfy Tak", "mKomfy Infinity"],
    model: "mKomfy_Sensor",
    vendor: "CTM Lyng",
    description: "mKomfy, stove guard",

    exposes: [
        e::battery(),
        e::battery_low(),
        e::temperature(),
        e::enum_("alarm_status", access::STATE, ["ok", "tamper", "high_temperatur", "timer", "battery_alarm", "error", "unknown"]).with_description("Alarm status."),
        e::binary("active", access::STATE, true, false).with_description("Stove guard active/inactive (Stove in use)"),
    ],

    from_zigbee: [
        fz::temperature(),
        fz::battery(),
        // fzLocal.ctm_stove_guard
        #{ cluster: "ctmStoveGuard", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let result = #{};
               if msg.data.alarmStatus != () {
                   result.alarm_status = get_from_lookup(msg.data.alarmStatus,
                       #{ "0": "ok", "1": "tamper", "2": "high_temperatur", "3": "timer", "4": "battery_alarm", "5": "error", "255": "unknown" });
               }
               if msg.data.batteryLow != () { result.battery_low = js_truthy(msg.data.batteryLow); }
               if msg.data.active != () { result.active = js_truthy(msg.data.active); }
               result
           } },
    ],

    extend: [
        custom_cluster("ctmStoveGuard", 65481, #{ "alarmStatus": #{ id: 1, type: 32, manufacturer_code: 4919 }, "batteryLow": #{ id: 2, type: 32, manufacturer_code: 4919 }, "stoveTemperature": #{ id: 3, type: 33, manufacturer_code: 4919 }, "ambientTemperature": #{ id: 4, type: 33, manufacturer_code: 4919 }, "active": #{ id: 5, type: 32, manufacturer_code: 4919 }, "runtime": #{ id: 6, type: 33, manufacturer_code: 4919 }, "runtimeTimeout": #{ id: 7, type: 33, manufacturer_code: 4919 }, "resetReason": #{ id: 8, type: 32, manufacturer_code: 4919 }, "dipSwitch": #{ id: 9, type: 32, manufacturer_code: 4919 }, "swVersion": #{ id: 10, type: 32, manufacturer_code: 4919 }, "hwVersion": #{ id: 11, type: 32, manufacturer_code: 4919 }, "bootloaderVersion": #{ id: 12, type: 32, manufacturer_code: 4919 }, "model": #{ id: 13, type: 33, manufacturer_code: 4919 }, "relayAddress": #{ id: 16, type: 240, manufacturer_code: 4919 }, "currentFlag": #{ id: 256, type: 32, manufacturer_code: 4919 }, "relayCurrent": #{ id: 257, type: 32, manufacturer_code: 4919 }, "relayStatus": #{ id: 258, type: 32, manufacturer_code: 4919 }, "externalButton": #{ id: 259, type: 32, manufacturer_code: 4919 }, "relayAlarm": #{ id: 260, type: 32, manufacturer_code: 4919 }, "relayAlarmStatus": #{ id: 261, type: 32, manufacturer_code: 4919 } }, #{ manufacturer_code: 4919 }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("msTemperatureMeasurement", #{ endpoint: 1 }),
        zcl::bind("ctmStoveGuard", #{ endpoint: 1 }),
        reporting::battery_percentage_remaining(#{ endpoint: 1 }),
        zcl::report("msTemperatureMeasurement", "measuredValue", 600, 3600, 100, #{ endpoint: 1 }),
        zcl::report("ctmStoveGuard", "alarmStatus", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("ctmStoveGuard", "batteryLow", 0, 65000, 0, #{ endpoint: 1 }),
        zcl::report("ctmStoveGuard", "active", 0, 3600, 0, #{ endpoint: 1 }),
    ],
});
