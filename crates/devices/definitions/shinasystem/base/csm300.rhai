// tzLocal.CSM300_SETUP of herdsman's src/devices/shinasystem.ts (CSM-300ZB_V2): each setting is
// a presentValue written to genAnalogInput

// key → [[value, presentValue], ..] of the settings that publish the value set
fn setup_values(key) {
    switch key {
        "led_state" => [["enable", 86], ["disable", 87]],
        "rf_state" => [["enable", 88], ["disable", 89]],
        "transaction_interval" => [["0ms", 90], ["200ms", 91], ["400ms", 92], ["600ms", 93], ["800ms", 94], ["1,000ms", 95]],
        "fast_in" => [["enable", 96], ["disable", 97]],
        "fast_out" => [["enable", 98], ["disable", 99]],
    }
}

fn tz_csm300_setup() {
    #{ key: ["rf_pairing_on", "counting_freeze", "tof_init", "led_state", "rf_state", "transaction_interval", "fast_in", "fast_out"],
       convert_set: |key, value, meta| {
           let write = |pv| zcl::write("genAnalogInput", [["presentValue", pv]]);
           // rf_pairing_on and tof_init write their value whatever is set
           if key == "rf_pairing_on" { return #{ actions: [write.call(81)] }; }
           if key == "tof_init" { return #{ actions: [write.call(83)] }; }
           if key == "counting_freeze" {
               assert_string(value, key);
               let v = value.to_lower();
               if v == "on" { return #{ actions: [write.call(82)], state: #{ counting_freeze: "ON" } }; }
               if v == "off" { return #{ actions: [write.call(84)], state: #{ counting_freeze: "OFF" } }; }
           } else {
               for entry in setup_values(key) {
                   if value == entry[0] {
                       let state = #{};
                       state[key] = value;
                       return #{ actions: [write.call(entry[1])], state: state };
                   }
               }
           }
           // herdsman writes the payload null that no case set
           throw "Cannot convert undefined or null to object";
       } }
}
