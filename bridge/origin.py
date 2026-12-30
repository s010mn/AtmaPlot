"""Loaded by OriginPilot 0.6.1 in a new Origin instance."""
import json
from pathlib import Path

plan = json.loads(Path(__file__).with_name("line.json").read_text(encoding="utf-8"))
sheet = op.new_sheet("w", lname="Data")
sheet.from_list(0, plan["x"], lname=plan["xlabel"], axis="X")
graph = op.new_graph(lname="AtmaPlot")
layer = graph[0]
entries = []
columns = [plan["x"]]
for i, series in enumerate(plan["series"], 1):
    sheet.from_list(i, series["y"], lname=series["label"], axis="Y")
    columns.append(series["y"])
    plot = layer.add_plot(sheet, colx=0, coly=i, type="l")
    plot.color = pub.colors[i - 1]
    plot.set_cmd("-w 750")
    if i > 1:
        plot.set_cmd(f"-d {i}")
    entries.append(f"\\l({i}) " + pub.text(series["label"]))

layer.rescale()
titles = {}
for axis in ("x", "y"):
    raw = plan[axis + "label"]
    layer.axis(axis).set_limits(*plan[axis + "lim"])
    set_axis_text(layer, axis, pub.text(raw))
    titles[axis] = (raw, pub.capture_title(layer, axis, raw, pub.text(raw)))
pub.axes(layer)
for value in plan["x_refs"]:
    pub.vline(layer, value)
layer.lt_exec("legend -r;")
legend = layer.label("Legend")
legend.text = "\n".join(entries)
pub.legend(layer, pos=plan["legend"])
written = legend.text
datasets = [p.name for p in layer.plot_list()]


def verify():
    saved = op.find_graph()
    gl = saved[0]
    for axis, title in titles.items():
        pub.verify_title(gl, axis, *title)
    plots = graph_info(saved)["layers"][0]["plots"]
    if [p["dataset"] for p in plots] != datasets or any(
        not p["dataset"] or p["type_id"] != 200 for p in plots
    ):
        raise RuntimeError("Reopened line datasets differ")
    if gl.label("Legend").text != written or not pub.check_legends(saved)["legends_inside"]:
        raise RuntimeError("Reopened legend changed or extends outside the frame")
    return {"line_datasets": datasets, "legend_position": plan["legend"]}


export_graph(graph, width=3307, columns=columns, verify=verify)
