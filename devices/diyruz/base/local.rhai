// Converters local to herdsman's src/devices/diyruz.ts (`fzLocal`) that several definitions
// share. Scripts use them with `import "local";` as `local::fz_keypad20_battery()`.

// fzLocal.keypad20_battery: `mainsVoltage` / 10 as the voltage, the battery by herdsman's
// "3V_2100" curve of that value (deprecated volts, so the curve, in mV, gives 0 for it)
fn fz_keypad20_battery() {
    #{ cluster: "genPowerCfg", types: ["readResponse", "attributeReport"],
       convert: |msg, meta| {
           let voltage = msg.data.mainsVoltage;
           if voltage == () { return (); }
           let voltage = voltage.to_float() / 10.0;
           #{ battery: battery_voltage_to_percentage(voltage, "3V_2100"), voltage: voltage }
       } }
}
