"""Check the text field and keyboard rules offscreen. Usage: python3 dev/keyboard_check.py --classic
- PaperHass keyboard (or landscape): the field does not ask for the system input method.
- reMarkable keyboard in portrait: the field asks for it, and the close button shows.
- Our keys, a hardware key and the clear button write into the field."""
import os, sys
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
from PySide6.QtCore import QUrl, Qt, QPointF, QEvent
from PySide6.QtGui import QGuiApplication, QKeyEvent
from PySide6.QtQuick import QQuickView, QQuickItem
here = os.path.dirname(os.path.abspath(__file__))
app = QGuiApplication(sys.argv)
view = QQuickView()
view.engine().addImportPath(os.path.join(here, "mock"))
view.setResizeMode(QQuickView.SizeRootObjectToView)
view.resize(1404, 1872)
view.setSource(QUrl.fromLocalFile(os.path.join(here, "host.qml")))
assert view.status() == QQuickView.Ready, [e.toString() for e in view.errors()]
view.show()
import time
def wait(sec):
    end = time.time() + sec
    while time.time() < end:
        app.processEvents(); time.sleep(0.02)
wait(0.8)                                   # the mock backend sends its data
root = view.rootObject().property("appItem")
fails = []
def check(name, ok):
    print(("ok   " if ok else "FAIL ") + name)
    if not ok: fails.append(name)
def spin():
    wait(0.1)
def field():
    return [f for f in root.findChildren(QQuickItem, "fieldInput") if f.isVisible()][0]
def accepts_im(item):
    return bool(item.flags() & QQuickItem.ItemAcceptsInputMethod)

root.setProperty("page", "settings"); spin()
s = {"dashboard": "", "calendars": [], "writable": [], "available": [], "rotation": 90, "week_start": 1, "version": "test"}

for rot, own, want_ro in [(90, True, True), (90, False, True), (0, True, True), (0, False, False)]:
    s["rotation"] = rot; root.setProperty("settings", s); root.setProperty("useOwnKeyboard", own); spin()
    f = field()
    f.forceActiveFocus(); spin()
    label = f"rotation {rot}, PaperHass keyboard {'on' if own else 'off'}"
    check(f"{label}: field read-only = {want_ro}", f.property("readOnly") == want_ro)
    check(f"{label}: asks system keyboard = {not want_ro}", accepts_im(f) == (not want_ro))
    check(f"{label}: kbTarget set", root.property("kbTarget") is not None)
    closes = [b for b in root.findChildren(QQuickItem) if b.property("text") == "Close keyboard"]
    check(f"{label}: close button shows = {not want_ro}", bool(closes) and closes[0].isVisible() == (not want_ro))
    f.setProperty("text", "")
    if want_ro:
        # our keyboard writes with insert(); a hardware key goes through Keys.onPressed
        kb = [k for k in root.findChildren(QQuickItem) if k.property("azerty") is not None][0]
        check(f"{label}: our keyboard shows", kb.isVisible())
        f.setProperty("cursorPosition", 0)
        ev = QKeyEvent(QEvent.KeyPress, Qt.Key_X, Qt.NoModifier, "x"); app.sendEvent(f, ev); spin()
        ev = QKeyEvent(QEvent.KeyPress, Qt.Key_Y, Qt.NoModifier, "y"); app.sendEvent(f, ev); spin()
        ev = QKeyEvent(QEvent.KeyPress, Qt.Key_Backspace, Qt.NoModifier, ""); app.sendEvent(f, ev); spin()
        check(f"{label}: hardware keys write ('x')", f.property("text") == "x")
        from PySide6.QtCore import QMetaObject, Q_ARG
        f.setProperty("cursorPosition", 1)
        QMetaObject.invokeMethod(kb, "put", Q_ARG("QVariant", "z")); spin()
        check(f"{label}: PaperHass keys write ('xz')", f.property("text") == "xz")
        clear = [c for c in f.parentItem().childItems() if c.property("text") == "\U000F0159"]
        check(f"{label}: clear button shows", bool(clear) and clear[0].isVisible())
    # Return closes a single-line field
    ev = QKeyEvent(QEvent.KeyPress, Qt.Key_Return, Qt.NoModifier, "\r"); app.sendEvent(f, ev); spin()
    check(f"{label}: Return closes the keyboard", root.property("kbTarget") is None and not f.hasActiveFocus())

print("all ok" if not fails else f"{len(fails)} failed")
sys.exit(1 if fails else 0)
