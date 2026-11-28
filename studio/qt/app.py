"""Qt Widgets comparison shell, using Rust NMP2 frame CLI (not separate evaluator)."""
import argparse,struct,subprocess,sys,time
from pathlib import Path
from PySide6.QtCore import Qt
from PySide6.QtGui import QImage,QPixmap,QShortcut,QKeySequence
from PySide6.QtWidgets import QApplication,QMainWindow,QWidget,QVBoxLayout,QHBoxLayout,QLabel,QSlider,QListWidget,QSpinBox,QPushButton,QDockWidget

class Studio(QMainWindow):
    def __init__(self,renderer,plan):
        super().__init__()
        self.renderer=str(Path(renderer).resolve());self.plan=str(Path(plan).resolve())
        with open(self.plan,'rb') as f:magic,self.w,self.h,self.n,*_=struct.unpack('<8I',f.read(32))
        if magic!=0x32504d4e or not 1<=self.n<=600 or not 1<=self.w<=4096 or not 1<=self.h<=4096:raise ValueError('invalid plan')
        self.setWindowTitle('Nymi Studio Lab — Qt');self.resize(1120,720);self.history=[];self.overrides={}
        self.canvas=QLabel();self.canvas.setAlignment(Qt.AlignCenter);self.canvas.setAccessibleName('Preview canvas')
        self.status=QLabel();self.timeline=QSlider(Qt.Horizontal);self.timeline.setRange(0,self.n-1);self.timeline.setAccessibleName('Timeline frame')
        root=QWidget();layout=QVBoxLayout(root);layout.addWidget(QLabel('NYMI / Studio Lab · Qt Widgets'));layout.addWidget(self.canvas,1);layout.addWidget(self.timeline);layout.addWidget(self.status);self.setCentralWidget(root)
        self.layers=QListWidget();self.layers.setAccessibleName('Draw commands')
        # Fixture has eleven draw commands in each frame. General documents use actual counts below.
        with open(self.plan,'rb') as f:
            header=struct.unpack('<8I',f.read(32));f.seek(4*header[4]*header[5]*header[6],1);self.counts=[]
            self.opacities=[]
            for _ in range(self.n):
                count=struct.unpack('<I',f.read(4))[0]
                if count>256:raise ValueError('command limit')
                self.counts.append(count);values=[]
                for _ in range(count):values.append(struct.unpack('<17I',f.read(68))[-1])
                self.opacities.append(values)
        dock=QDockWidget('Camadas',self);dock.setWidget(self.layers);self.addDockWidget(Qt.LeftDockWidgetArea,dock)
        ins=QWidget();il=QVBoxLayout(ins);self.opacity=QSpinBox();self.opacity.setRange(0,255);self.opacity.setAccessibleName('Opacity')
        il.addWidget(QLabel('Opacidade do comando'));il.addWidget(self.opacity);undo=QPushButton('Desfazer (Ctrl+Z)');il.addWidget(undo);il.addStretch()
        dock2=QDockWidget('Inspetor',self);dock2.setWidget(ins);self.addDockWidget(Qt.RightDockWidgetArea,dock2)
        self.timeline.valueChanged.connect(self.seek);self.layers.currentRowChanged.connect(self.select);self.opacity.valueChanged.connect(self.edit);undo.clicked.connect(self.undo)
        QShortcut(QKeySequence('Ctrl+Z'),self,activated=self.undo)
        self.seek(0)
    def select(self,index):
        f=self.timeline.value()
        self.opacity.blockSignals(True)
        self.opacity.setValue(self.overrides.get(f,(index,self.opacities[f][index]))[1] if 0<=index<self.counts[f] and self.overrides.get(f,(index,0))[0]==index else (self.opacities[f][index] if 0<=index<self.counts[f] else 255))
        self.opacity.blockSignals(False)
    def seek(self,f):
        old=max(0,self.layers.currentRow());self.layers.blockSignals(True);self.layers.clear()
        self.layers.addItems([f'Draw {i:02}' for i in range(self.counts[f])]);self.layers.setCurrentRow(min(old,self.counts[f]-1));self.layers.blockSignals(False)
        self.select(self.layers.currentRow());self.render()
    def edit(self,v):
        f=self.timeline.value();i=self.layers.currentRow()
        if i<0:return
        self.history.append((f,self.overrides.get(f)));self.overrides[f]=(i,v);self.render()
    def undo(self):
        if not self.history:return
        f,old=self.history.pop()
        if old is None:self.overrides.pop(f,None)
        else:self.overrides[f]=old
        self.timeline.blockSignals(True);self.timeline.setValue(f);self.timeline.blockSignals(False);self.seek(f)
    def render(self):
        f=self.timeline.value();args=[self.renderer,'--rig-frame',self.plan,str(f)]
        if f in self.overrides:args.extend(map(str,self.overrides[f]))
        start=time.perf_counter();raw=subprocess.check_output(args,timeout=5)
        if len(raw)!=self.w*self.h*4:raise RuntimeError('frame size mismatch')
        img=QImage(raw,self.w,self.h,self.w*4,QImage.Format_RGBA8888_Premultiplied).copy()
        self.canvas.setPixmap(QPixmap.fromImage(img).scaled(self.w*2,self.h*2,Qt.KeepAspectRatio,Qt.FastTransformation))
        self.last_frame=raw;self.last_ms=(time.perf_counter()-start)*1000
        self.status.setText(f'Frame {f} / {self.n-1} · {f/30:.3f}s · CPU + subprocess {self.last_ms:.2f} ms')
def main():
    p=argparse.ArgumentParser();p.add_argument('renderer');p.add_argument('plan');p.add_argument('--smoke',type=Path)
    a=p.parse_args();app=QApplication([]);w=Studio(a.renderer,a.plan);w.show()
    if a.smoke:
        app.processEvents();w.timeline.setValue(min(30,w.n-1));before=w.last_frame;w.layers.setCurrentRow(0);w.opacity.setValue(0)
        assert w.last_frame!=before;w.undo();assert w.last_frame==before
        app.processEvents();assert w.grab().save(str(a.smoke))
        print(f'Qt smoke passed; single preview including subprocess: {w.last_ms:.3f} ms')
        return 0
    return app.exec()
if __name__=='__main__':sys.exit(main())
