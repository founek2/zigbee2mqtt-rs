// Tuya TS0601_garage_door_opener — Garage door opener
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0601_garage_door_opener").

device(#{
    fingerprint: [
        #{ model_id: "TS0601", manufacturer_name: "_TZE200_nklqjk62" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_nklqjk62" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE204_jktmrpoj" },
        #{ model_id: "TS0601", manufacturer_name: "_TZE284_nklqjk62" },
    ],
    model: "TS0601_garage_door_opener",
    vendor: "Tuya",
    description: "Garage door opener",
    white_label: [
        #{ vendor: "MatSee Plus", model: "PJ-ZGD01", description: "Garage door opener", fingerprint: [#{ manufacturer_name: "_TZE204_nklqjk62" }, #{ manufacturer_name: "_TZE284_nklqjk62" }] },
        #{ vendor: "Moes", model: "ZM-102-M", description: "Garage door opener", fingerprint: [#{ manufacturer_name: "_TZE204_jktmrpoj" }] },
    ],

    extend: [
        tuya::magic_packet(),
        tuya::dp_binary(#{ name: "trigger", dp: 1, type: 1, value_on: [true, true], value_off: [false, false], description: "Request door to close (= false) or open (= true), will not pulse output if contact shows door is already in requested state" }),
        tuya::dp_numeric(#{ name: "countdown", dp: 2, type: 2, description: "Countdown to trigger door movement after a certain time, will pulse output in all cases", unit: "s", value_min: 0, value_max: 43200 }),
        tuya::dp_binary(#{ name: "garage_door_contact", dp: 3, type: 1, value_on: [true, false], value_off: [false, true], description: "Indicates if the garage door contact is closed (= true) or open (= false)", read_only: true }),
        tuya::dp_numeric(#{ name: "run_time", dp: 4, type: 2, description: "Configure the time to wait for the door contact status to change before triggering a run time alarm", unit: "s", value_min: 0, value_max: 120 }),
        tuya::dp_numeric(#{ name: "open_alarm_time", dp: 5, type: 2, description: "Configure the amount of time the door may be open before an open time alarm is triggered", unit: "s", value_min: 0, value_max: 86400 }),
        tuya::dp_enum_lookup(#{ name: "status", dp: 12, type: 4, description: "Indicates run time alarm, door open alarm or normal status, will not return to normal until door is triggered again", lookup: #{ "Open Time Alarm": 0, "Run Time Alarm": 1, "Normal": 2 }, read_only: true, expose: e::enum_("status", access::STATE, ["Open Time Alarm", "Run Time Alarm", "Normal"]).with_description("Indicates run time alarm, door open alarm or normal status, will not return to normal until door is triggered again") }),
    ],
});
