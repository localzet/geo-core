import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const {compareBuilding}=await import(pathToFileURL(resolve(process.argv[2],'site/matching.mjs')).href);
const request=JSON.parse(readFileSync(0,'utf8'));
const feature=(f,subject)=>({type:'Feature',id:f.id,geometry:f.geometry,properties:subject?{_source:f.role==='display_fragment'?'overture':'osm',building:'yes',...(f.role==='building_part'?{'building:part':'yes'}:{}),...(f.role==='display_fragment'?{_geometry:'display_tile_fragment'}:{})}:{_source:'nspd',_category:f.role==='parcel'?36368:36369,cad_num:f.id}});
const r=compareBuilding(feature(request.subject.features[0],true),request.reference.features.map(f=>feature(f,false)));
console.log(JSON.stringify({status:r.status==='no_cadastre_loaded'?'no_reference_loaded':r.status,candidates:r.candidates.map(c=>({reference_id:c.id,metrics:{iou:c.iou,coverage_subject:c.coverageFactual,coverage_reference:c.coverageCadastre}}))}));
