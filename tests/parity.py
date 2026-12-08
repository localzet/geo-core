#!/usr/bin/env python3
"""Independent GEOS oracle and pinned stand comparison. Test tooling only."""
import argparse, json, math, pathlib, subprocess
import shapely
from shapely.geometry import shape
from shapely.affinity import affine_transform

ROOT=pathlib.Path(__file__).resolve().parents[1]
TOL=2e-6
def run(argv,request):
    p=subprocess.run(argv,input=json.dumps(request),text=True,capture_output=True,check=True)
    return json.loads(p.stdout)
def metrics(a,b):
    # The same explicitly defined affine CRS approximation; the overlay is independent GEOS.
    west,south,_,_=a.bounds
    sx=math.cos(math.radians(south))*111195
    sy=111195
    # translate first to avoid subtracting large projected coordinates.
    from shapely.affinity import translate, scale
    a=scale(translate(a,-west,-south),sx,sy,origin=(0,0))
    b=scale(translate(b,-west,-south),sx,sy,origin=(0,0))
    i=a.intersection(b).area
    if i<=0:return None
    return {"iou":i/(a.area+b.area-i),"coverage_subject":i/a.area,"coverage_reference":i/b.area,
            "subject_area_m2_approx":a.area,"reference_area_m2_approx":b.area,"intersection_area_m2_approx":i}
def close(a,b,relative=False):
    return abs(a-b)<=TOL*(max(1,abs(b)) if relative else 1)
def main():
    p=argparse.ArgumentParser()
    p.add_argument("--binary",required=True)
    p.add_argument("--stand",required=True)
    p.add_argument("--report",default="parity-report.json")
    args=p.parse_args()
    cases=json.loads((ROOT/"fixtures/parity-v1.json").read_text())
    report={"schema":1,"geos":shapely.geos_version_string,"shapely":shapely.__version__,"stand_commit":"86793ed8868181eda6b28a7d7b206de1783619f01eac8703ba075a5ba92b97d6","absolute_ratio_tolerance":TOL,"cases":[],"passed":False}
    failed=[]
    try:
        for case in cases:
            name=case["name"];q=case["request"];row={"name":name}
            try:
                result=run([args.binary,"compare"],q)
                assert result["legal_confirmation"] is False
                m=result["matches"][0]
                assert m["status"]==case["expected"],(m["status"],case["expected"])
                actual={c["reference_id"]:c["metrics"] for c in m["candidates"]}
                row["rust_status"]=m["status"]
                if "expected_iou" in case:
                    assert close(m["candidates"][0]["metrics"]["iou"],case["expected_iou"])
                if case["geos"]:
                    a=shape(q["subject"]["features"][0]["geometry"])
                    assert a.is_valid
                    expected={}
                    for f in q["reference"]["features"]:
                        if f["role"]!="building_footprint":continue
                        b=shape(f["geometry"]);assert b.is_valid
                        score=metrics(a,b)
                        if score:expected[f["id"]]=score
                    assert actual.keys()==expected.keys(),(actual.keys(),expected.keys())
                    for id,score in expected.items():
                        for k,v in score.items():
                            assert close(actual[id][k],v,k.endswith("_approx")),(id,k,actual[id][k],v)
                    row["geos"]="pass"
                else:row["geos"]="excluded_invalid_or_unsupported"
                if case["js"]:
                    legacy=run(["node",str(ROOT/"tests/stand-reference.mjs"),args.stand],q)
                    assert legacy["status"]==m["status"],(legacy["status"],m["status"])
                    old={c["reference_id"]:c["metrics"] for c in legacy["candidates"]}
                    assert old.keys()==actual.keys()
                    for id,score in old.items():
                        for k,v in score.items():
                            assert close(actual[id][k],v),(id,k,actual[id][k],v)
                    row["js"]="pass"
                else:row["js"]="deliberate_policy_difference"
                row["passed"]=True
            except Exception as e:
                row.update(passed=False,error=str(e))
                failed.append(name)
            report["cases"].append(row)
            print(json.dumps(row),flush=True)
        report["passed"]=not failed
    finally:
        pathlib.Path(args.report).write_text(json.dumps(report,indent=2)+"\n")
    if failed:raise SystemExit("Parity failures: "+", ".join(failed))
if __name__=="__main__":main()
