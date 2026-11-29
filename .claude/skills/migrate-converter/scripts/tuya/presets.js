// prints {name: presetJSON} for herdsman presets taking no argument
const path=require('path');
const pkg=path.dirname(require.resolve('zigbee-herdsman-converters/package.json'));
const ex=require(path.join(pkg,'dist/lib/exposes.js'));
const names=process.argv.slice(2); const out={};
for (const n of names){ const k=n.replace(/_$/,''); try{ const p=ex.presets[k]; if(p) out[n]=JSON.parse(JSON.stringify(p())); }catch(e){} }
try{ out["power_outage_count(false)"]=JSON.parse(JSON.stringify(ex.presets.power_outage_count(false))); out["power_outage_count"]=JSON.parse(JSON.stringify(ex.presets.power_outage_count())); }catch(e){}
console.log(JSON.stringify(out));
