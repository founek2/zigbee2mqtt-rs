// easyiot ZB-ZL01 — Smart door lock
// Port of the zigbee-herdsman-converters definition (src/devices/easyiot.ts, "ZB-ZL01").

import "local";

device(#{
    fingerprint: [
        #{ model_id: "ZB-ZL01", manufacturer_name: "easyiot" },
    ],
    model: "ZB-ZL01",
    vendor: "easyiot",
    description: "Smart door lock",

    exposes: [
        e::numeric("lock_status", access::STATE_GET).with_description("Lock status reported by the lock, 0 means locked, 1 means unlocked"),
        e::text("unlock_door", access::SET).with_description("Enter password to unlock door"),
        e::composite("unlock_door_with_timeout", "unlock_door_with_timeout", access::ALL).with_feature(e::numeric("timeout", access::SET).with_description("Number of seconds the PIN code is valid, 0 means lock will be re-locked")).with_feature(e::text("pin_code", access::SET).with_label("PIN code").with_description("Pincode to set, set pincode to null to clear")),
        e::composite("ephemeral_pin_code", "ephemeral_pin_code", access::SET).with_feature(e::numeric("start_time", access::SET).with_description("Temporary PIN start time (UNIX timestamp in seconds)")).with_feature(e::numeric("end_time", access::SET).with_description("Temporary PIN end time (UNIX timestamp in seconds)")).with_feature(e::numeric("userid", access::SET).with_description("User ID for the temporary PIN (1-20)").with_value_min(1).with_value_max(20)).with_feature(e::numeric("valid_times", access::SET).with_description("Number of times the temporary PIN can be used (0-255, 0 means unlimited)").with_value_min(0).with_value_max(255)).with_feature(e::text("pincode", access::SET).with_description("The temporary PIN code (numeric string)")),
        e::composite("ephemeral_clear_pin_code", "ephemeral_clear_pin_code", access::SET).with_feature(e::numeric("userid", access::SET).with_description("User ID for the temporary PIN (1-20)").with_value_min(1).with_value_max(20)),
        e::composite("ephemeral_clear_all_pin_code", "ephemeral_clear_all_pin_code", access::SET),
    ],
    to_zigbee: [local::tz_zl01_unlock(), local::tz_zl01_unlock_with_timeout(), local::tz_zl01_ephemeral_pin(), local::tz_zl01_clear_ephemeral_pin(), local::tz_zl01_clear_all_ephemeral_pins()],

    extend: [
        custom_cluster("closuresDoorLock", 257, #{  }, #{ commands: #{ "unlockDoorWithTimeout": #{ id: 3, parameters: [#{ "name": "timeout", "type": 35 }, #{ "name": "pincodevalue", "type": 65 }], response: 3 }, "setEphemeralPin": #{ id: 182, parameters: [#{ "name": "startTime", "type": 35 }, #{ "name": "endTime", "type": 35 }, #{ "name": "userid", "type": 33 }, #{ "name": "validTimes", "type": 32 }, #{ "name": "pincodevalue", "type": 65 }], response: 182 }, "clearEphemeralPin": #{ id: 184, parameters: [#{ "name": "userid", "type": 33 }], response: 184 }, "clearAllEphemeralPins": #{ id: 185, parameters: [], response: 185 } }, commands_response: #{ "unlockDoorRsp": #{ id: 1, parameters: [#{ "name": "status", "type": 48 }], required: true }, "unlockWithTimeoutRsp": #{ id: 3, parameters: [#{ "name": "status", "type": 48 }] }, "setEphemeralPinRsp": #{ id: 182, parameters: [#{ "name": "status", "type": 32 }] }, "clearEphemeralPinRsp": #{ id: 184, parameters: [#{ "name": "status", "type": 32 }] }, "clearAllEphemeralPinsRsp": #{ id: 185, parameters: [#{ "name": "status", "type": 32 }] } } }),
        battery(#{ percentage_reporting_config: #{ min: 30, max: 1800, change: 1 } }),
    ],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
    ],
});
