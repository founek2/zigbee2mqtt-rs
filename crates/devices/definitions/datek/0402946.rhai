// Datek 0402946 — Zigbee module for ID lock
// Port of the zigbee-herdsman-converters definition (src/devices/datek.ts, "0402946"), with its
// local converters fzLocal.idlock / idlock_fw and the five tzLocal.idlock_* setters.

// Zcl.ManufacturerCode.DATEK_WIRELESS_AS
const DATEK = #{ manufacturer_code: 0x1337 };

// fzLocal.idlock's lookups; a value outside them publishes nothing
fn service_modes() {
    // From Datek manual: 0: Deactivated, 1: 1x use, 2: 2x uses, 3: 5x uses, 4: 10x uses,
    // 5: Random PIN 1x use, 6: Random PIN 24 hours, 7: Always valid, 8: 12 hours, 9: 24 hours
    #{ "0": "deactivated", "1": "random_pin_1x_use", "5": "random_pin_1x_use",
       "6": "random_pin_24_hours", "9": "random_pin_24_hours" }
}

fn lock_modes() {
    #{ "0": "auto_off_away_off", "1": "auto_on_away_off", "2": "auto_off_away_on", "3": "auto_on_away_on" }
}

// herdsman compares the attribute with `=== true`; the device reports these booleans as numbers
// (zigbee-herdsman decodes BOOLEAN as a number), so they are published as false
fn strictly_true(value) {
    type_of(value) == "bool" && value
}

// tzLocal.idlock_*: writes the attribute with the manufacturer code and publishes the value;
// the get reads it by name
fn setter(key, attribute, id, data_type, encode) {
    #{ key: [key],
       convert_set: |key, value, meta| {
           let state = #{};
           state[key] = value;
           #{ actions: [zcl::write("closuresDoorLock", id, data_type, encode.call(value), global::DATEK)], state: state }
       },
       convert_get: |key, meta| [zcl::read("closuresDoorLock", [attribute], global::DATEK)] }
}

fn report_item(attribute) {
    #{ attribute: attribute, min: 0, max: 3600, change: 1 }
}

device(#{
    zigbee_model: ["ID Lock 150", "ID Lock 202"],
    model: "0402946",
    vendor: "Datek",
    description: "Zigbee module for ID lock",
    pin_code_count: 109,

    exposes: [
        e::lock(),
        e::battery(),
        e::pincode(),
        e::door_state(),
        e::lock_action(),
        e::lock_action_source_name(),
        e::lock_action_user(),
        e::sound_volume(),
        e::binary("master_pin_mode", access::ALL, true, false).with_description("Allow Master PIN Unlock"),
        e::binary("rfid_enable", access::ALL, true, false).with_description("Allow RFID to Unlock"),
        e::binary("relock_enabled", access::ALL, true, false).with_description("Allow Auto Re-Lock"),
        e::enum_("lock_mode", access::ALL, ["auto_off_away_off", "auto_on_away_off", "auto_off_away_on", "auto_on_away_on"]).with_description("Lock-Mode of the Lock"),
        e::enum_("service_mode", access::ALL, ["deactivated", "random_pin_1x_use", "random_pin_24_hours"]).with_description("Service Mode of the Lock"),
    ],

    from_zigbee: [
        fz::lock(),
        fz::battery(),
        fz::lock_operation_event(),
        fz::lock_programming_event(),
        // fzLocal.idlock
        #{ cluster: "closuresDoorLock", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let data = msg.data;
               let result = #{};
               if "masterPinMode" in data { result.master_pin_mode = strictly_true(data.masterPinMode); }
               if "rfidEnable" in data { result.rfid_enable = strictly_true(data.rfidEnable); }
               if "serviceMode" in data {
                   let mode = service_modes()[`${data.serviceMode}`];
                   if mode != () { result.service_mode = mode; }
               }
               if "lockMode" in data {
                   let mode = lock_modes()[`${data.lockMode}`];
                   if mode != () { result.lock_mode = mode; }
               }
               if "relockEnabled" in data { result.relock_enabled = strictly_true(data.relockEnabled); }
               result
           } },
        // fzLocal.idlock_fw
        #{ cluster: "genBasic", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let result = #{};
               if "lockFw" in msg.data { result.idlock_lock_fw = msg.data.lockFw; }
               result
           } },
        fz::lock_pin_code_response(),
        fz::lock_programming_event_read_pincode(),
    ],
    to_zigbee: [
        tz::lock(),
        tz::lock_sound_volume(),
        setter("master_pin_mode", "masterPinMode", 16384, "bool", |value| if value == true { 1 } else { 0 }),
        setter("rfid_enable", "rfidEnable", 16385, "bool", |value| if value == true { 1 } else { 0 }),
        setter("service_mode", "serviceMode", 16387, "uint8",
               |value| get_from_lookup(value, [["deactivated", 0], ["random_pin_1x_use", 5], ["random_pin_24_hours", 6]])),
        setter("lock_mode", "lockMode", 16388, "uint8",
               |value| get_from_lookup(value, [["auto_off_away_off", 0], ["auto_on_away_off", 1], ["auto_off_away_on", 2], ["auto_on_away_on", 3]])),
        setter("relock_enabled", "relockEnabled", 16389, "bool", |value| if value == true { 1 } else { 0 }),
        tz::pincode_lock(),
    ],

    extend: [
        custom_cluster("closuresDoorLock", 257, #{ "masterPinMode": #{ id: 16384, type: 16, write: true }, "rfidEnable": #{ id: 16385, type: 16, write: true }, "hingeMode": #{ id: 16386, type: 16, write: true }, "serviceMode": #{ id: 16387, type: 32, write: true }, "lockMode": #{ id: 16388, type: 32, write: true }, "relockEnabled": #{ id: 16389, type: 16, write: true }, "audioVolume": #{ id: 16390, type: 32, write: true, min: 0, max: 5 } }),
        custom_cluster("genBasic", 0, #{ "lockFw": #{ id: 20480, type: 66 } }),
    ],

    configure: [
        zcl::bind("closuresDoorLock", #{ endpoint: 1 }),
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::report("closuresDoorLock", "lockState", 0, 3600, 0, #{ endpoint: 1 }),
        zcl::report("genPowerCfg", "batteryPercentageRemaining", 3600, 65000, 0, #{ endpoint: 1 }),
        zcl::read("genPowerCfg", ["batteryPercentageRemaining"], #{ endpoint: 1 }),
        zcl::report("closuresDoorLock",
                    ["masterPinMode", "rfidEnable", "serviceMode", "lockMode", "relockEnabled"].map(report_item),
                    #{ manufacturer_code: DATEK.manufacturer_code, endpoint: 1 }),
        zcl::read("closuresDoorLock", ["lockState", "soundVolume", "doorState"], #{ endpoint: 1 }),
        zcl::read("closuresDoorLock", ["masterPinMode", "rfidEnable", "serviceMode", "lockMode", "relockEnabled"], #{ manufacturer_code: DATEK.manufacturer_code, endpoint: 1 }),
        zcl::read("genBasic", ["lockFw"], #{ manufacturer_code: DATEK.manufacturer_code, endpoint: 1 }),
    ],
});
