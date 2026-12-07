"""Render the QML app offscreen with the mock AppLoad module. Usage: python3 render.py out_dir"""
import os, sys
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
from PySide6.QtCore import QUrl, QTimer, qInstallMessageHandler, QtMsgType
from PySide6.QtGui import QGuiApplication
from PySide6.QtQuick import QQuickView
here = os.path.dirname(os.path.abspath(__file__))
out = sys.argv[1] if len(sys.argv) > 1 else "shots"
os.makedirs(out, exist_ok=True)
problems = []
def handler(mode, ctx, msg):
    print(msg)
    if mode in (QtMsgType.QtWarningMsg, QtMsgType.QtCriticalMsg, QtMsgType.QtFatalMsg) and ("qml" in msg.lower() or "file:" in msg):
        problems.append(msg)
qInstallMessageHandler(handler)
app = QGuiApplication(sys.argv)
view = QQuickView()
view.engine().addImportPath(os.path.join(here, "mock"))
view.setResizeMode(QQuickView.SizeRootObjectToView)
view.resize(1404, 1872)
# wrapper: AppLoad gives the app a parent item
view.setSource(QUrl.fromLocalFile(os.path.join(here, "host.qml")))
if view.status() != QQuickView.Ready:
    for e in view.errors(): print("ERR", e.toString())
    sys.exit(1)
view.show()
root = view.rootObject().findChild(object, "paperhass") or view.rootObject()
steps = [("dashboard", None), ("calendar", None), ("week", None), ("event", None), ("settings", None)]
i = 0
def shot():
    global i
    name = steps[i][0]
    view.grabWindow().save(os.path.join(out, f"{i}-{name}.png"))
    i += 1
    if i >= len(steps):
        app.quit(); return
    nxt = steps[i][0]
    r = view.rootObject().property("appItem")
    if nxt == "week":
        r.setProperty("page", "calendar")
        cal = r.findChild(object, "calendarPage"); cal.setProperty("week", True)
    else:
        r.setProperty("page", nxt)
    QTimer.singleShot(400, shot)
QTimer.singleShot(600, shot)
app.exec()
if problems:
    print(f"{len(problems)} QML problem(s)"); sys.exit(1)
print("render ok")
