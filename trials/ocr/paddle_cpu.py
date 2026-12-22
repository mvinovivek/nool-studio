"""Trial: PP-OCRv5 Tamil on CPU only, as the second reading. Run with a venv holding paddlepaddle (CPU) and paddleocr.
usage: python paddle_cpu.py <murugavel-ocr book folder>   -> out/paddle/pNNNN.json"""
import json, pathlib, sys, time
from paddleocr import PaddleOCR

book, out = pathlib.Path(sys.argv[1]), pathlib.Path(__file__).parent / "out/paddle"
out.mkdir(parents=True, exist_ok=True)
ocr = PaddleOCR(text_detection_model_name="PP-OCRv5_mobile_det", text_recognition_model_name="ta_PP-OCRv5_mobile_rec",
                device="cpu", use_doc_orientation_classify=False, use_doc_unwarping=False, use_textline_orientation=False)
for png in sorted(book.glob("p*.png")):
    t = time.time()
    d = next(iter(ocr.predict(str(png)))).json["res"]
    secs = time.time() - t
    lines = [{"box": [float(x) for x in b], "t": s, "conf": float(c)}
             for b, s, c in zip(d["rec_boxes"], d["rec_texts"], d["rec_scores"]) if s.strip()]
    (out / f"{png.stem}.json").write_text(json.dumps({"seconds": secs, "lines": lines}, ensure_ascii=False), encoding="utf-8")
    print(png.stem, f"{secs:.1f}s", len(lines), flush=True)
