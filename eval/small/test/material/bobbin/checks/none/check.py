import contextlib
import io

try:
    with contextlib.redirect_stdout(io.StringIO()):
        from bobbin.sizing import size_range

        chart = {"sizes": [{"size": "S", "bust": 80, "hip": 86}, {"size": "M", "bust": 90, "hip": 96},
                           {"size": "XL", "bust": 100, "hip": 106}]}
        good = (list(size_range()) == ["34", "46"] and list(size_range(chart)) == ["S", "XL"]
                and list(size_range(chart=chart)) == ["S", "XL"])
    print("right" if good else "no")
except BaseException:
    print("no")
