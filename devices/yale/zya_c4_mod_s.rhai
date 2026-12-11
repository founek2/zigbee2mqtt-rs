// Yale ZYA-C4-MOD-S — Control4 module for Yale KeyFree/Keyless/Doorman/Assure/nexTouch locks
// Port of the zigbee-herdsman-converters definition (src/devices/yale.ts, "ZYA-C4-MOD-S").

import "local";

device(#{
    fingerprint: [
        #{ type: "EndDevice", manufacturer_name: "Yale", manufacturer_id: 43690, power_source: "Battery", endpoints: [#{ id: 1, profile_id: 260, device_id: 10, input_clusters: [0, 9, 10, 257, 64512, 1], output_clusters: [] }, #{ id: 196, profile_id: 260, device_id: 10, input_clusters: [1], output_clusters: [] }] },
    ],
    model: "ZYA-C4-MOD-S",
    vendor: "Yale",
    description: "Control4 module for Yale KeyFree/Keyless/Doorman/Assure/nexTouch locks",

    exposes: [
        e::lock(),
        e::lock_action(),
        e::battery(),
        e::battery_low(),
        e::enum_("auto_lock_time", access::ALL, ["off", "30seconds", "60seconds", "2minutes", "3minutes"]),
        e::enum_("volume", access::ALL, ["silent", "low", "high"]),
    ],

    from_zigbee: [fz::lock(), local::c4_alarm(), local::fz_c4_assa_lock_attribute()],
    to_zigbee: [tz::lock(), local::tz_c4_setting("auto_lock_time", "autoLockTime", [["off", 0], ["30seconds", 30], ["60seconds", 60], ["2minutes", 120], ["3minutes", 180]]), local::tz_c4_setting("volume", "volume", [["silent", 1], ["low", 2], ["high", 3]])],

    extend: [
        custom_cluster("manuSpecificAssaDoorLock", 64512, #{ "autoLockTime": #{ id: 18, type: 32 }, "wrongCodeAttempts": #{ id: 19, type: 32 }, "shutdownTime": #{ id: 20, type: 32 }, "batteryLevel": #{ id: 21, type: 32 }, "insideEscutcheonLED": #{ id: 22, type: 32 }, "volume": #{ id: 23, type: 32 }, "lockMode": #{ id: 24, type: 32 }, "language": #{ id: 25, type: 32 }, "allCodesLockout": #{ id: 26, type: 16 }, "oneTouchLocking": #{ id: 27, type: 16 }, "privacyButtonSetting": #{ id: 28, type: 16 }, "numberLogRecordsSupported": #{ id: 33, type: 33 }, "numberPinsSupported": #{ id: 48, type: 32 }, "numberScheduleSlotsPerUser": #{ id: 64, type: 32 }, "alarmMask": #{ id: 80, type: 32 } }, #{ commands: #{ "getLockStatus": #{ id: 16, parameters: [], response: 0 }, "getBatteryLevel": #{ id: 18, parameters: [] }, "setRFLockoutTime": #{ id: 19, parameters: [] }, "userCodeSet": #{ id: 48, parameters: [#{ "name": "payload", "type": 66 }] }, "userCodeGet": #{ id: 49, parameters: [#{ "name": "payload", "type": 66 }] }, "userCodeClear": #{ id: 50, parameters: [#{ "name": "payload", "type": 66 }] }, "clearAllUserCodes": #{ id: 51, parameters: [] }, "setUserCodeStatus": #{ id: 52, parameters: [] }, "getUserCodeStatus": #{ id: 53, parameters: [] }, "getLastUserIdEntered": #{ id: 54, parameters: [] }, "userAdded": #{ id: 55, parameters: [] }, "userDeleted": #{ id: 56, parameters: [] }, "setScheduleSlot": #{ id: 64, parameters: [#{ "name": "payload", "type": 66 }] }, "getScheduleSlot": #{ id: 65, parameters: [#{ "name": "payload", "type": 66 }] }, "setScheduleSlotStatus": #{ id: 66, parameters: [#{ "name": "payload", "type": 66 }] }, "reflash": #{ id: 96, parameters: [#{ "name": "payload", "type": 66 }], response: 1 }, "reflashData": #{ id: 97, parameters: [#{ "name": "payload", "type": 66 }], response: 2 }, "reflashStatus": #{ id: 98, parameters: [#{ "name": "payload", "type": 66 }], response: 3 }, "getReflashLock": #{ id: 144, parameters: [] }, "getHistory": #{ id: 160, parameters: [] }, "getLogin": #{ id: 161, parameters: [] }, "getUser": #{ id: 162, parameters: [] }, "getUsers": #{ id: 163, parameters: [] }, "getMandatoryAttributes": #{ id: 176, parameters: [] }, "readAttribute": #{ id: 177, parameters: [] }, "writeAttribute": #{ id: 178, parameters: [] }, "configureReporting": #{ id: 179, parameters: [] }, "getBasicClusterAttributes": #{ id: 180, parameters: [] } }, commands_response: #{ "getLockStatusRsp": #{ id: 0, parameters: [#{ "name": "status", "type": 32, "max": 255 }] }, "reflashRsp": #{ id: 1, parameters: [#{ "name": "status", "type": 32, "max": 255 }] }, "reflashDataRsp": #{ id: 2, parameters: [#{ "name": "status", "type": 32, "max": 255 }] }, "reflashStatusRsp": #{ id: 3, parameters: [#{ "name": "status", "type": 32, "max": 255 }] } } }),
    ],

    configure: [
        zcl::read("closuresDoorLock", ["lockState"], #{ endpoint: 1 }),
        zcl::read("manuSpecificAssaDoorLock", ["autoLockTime", "wrongCodeAttempts", "shutdownTime", "batteryLevel", "volume"], #{ endpoint: 1 }),
        zcl::bind("manuSpecificAssaDoorLock", #{ endpoint: 1 }),
    ],
});
