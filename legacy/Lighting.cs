using System;
using System.IO;
using System.Linq;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Windows.Forms;

internal sealed class PaletteChip : Button
{
    protected override void OnPaint(PaintEventArgs e)
    {
        e.Graphics.Clear(Parent.BackColor);
        e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;
        using (var path=Theme.Rounded(new Rectangle(1,1,Width-2,Height-2),6))
        using (var fill=new SolidBrush(BackColor))
        {
            e.Graphics.FillPath(fill,path);
            if ((Focused && ShowFocusCues) || ClientRectangle.Contains(PointToClient(Cursor.Position)))
                e.Graphics.DrawPath(Pens.White,path);
        }
    }
}

internal sealed class Spectrum : Control {
    double h=235,s=1,v=1;bool hueDrag;
    public Action<Color> Changed;
    public Spectrum(){DoubleBuffered=true;ResizeRedraw=true;Cursor=Cursors.Cross;AccessibleName="Nasycenie, jasność i odcień";}
    public static Color RGB(double h,double s,double v){double c=v*s,x=c*(1-Math.Abs((h/60)%2-1)),m=v-c;double[] a=h<60?new[]{c,x,0}:h<120?new[]{x,c,0}:h<180?new[]{0,c,x}:h<240?new[]{0,x,c}:h<300?new[]{x,0,c}:new[]{c,0,x};return Color.FromArgb((int)Math.Round((a[0]+m)*255),(int)Math.Round((a[1]+m)*255),(int)Math.Round((a[2]+m)*255));}
    public void Set(Color c){int max=Math.Max(c.R,Math.Max(c.G,c.B)),min=Math.Min(c.R,Math.Min(c.G,c.B));if(max!=min)h=c.GetHue();s=max==0?0:1.0-min/(double)max;v=max/255.0;Invalidate();}
    protected override void OnPaint(PaintEventArgs e)
    {
        if (Width<20 || Height<50) return;
        Graphics g=e.Graphics;
        g.Clear(BackColor);
        g.SmoothingMode=SmoothingMode.AntiAlias;
        var area=new Rectangle(0,0,Width,Height-25);
        using (var path=Theme.Rounded(area,8))
        using (var saturation=new LinearGradientBrush(area,Color.White,RGB(h,1,1),0f))
        using (var value=new LinearGradientBrush(area,Color.FromArgb(0,0,0,0),Color.Black,90f))
        {
            g.FillPath(saturation,path);
            g.FillPath(value,path);
        }
        var strip=new Rectangle(0,Height-15,Width,14);
        using (var path=Theme.Rounded(strip,7))
        using (var brush=new LinearGradientBrush(strip,Color.Red,Color.Red,0f))
        {
            brush.InterpolationColors=new ColorBlend {
                Colors=new[]{Color.Red,Color.Yellow,Color.Lime,Color.Cyan,Color.Blue,Color.Magenta,Color.Red},
                Positions=new[]{0f,1f/6,2f/6,3f/6,4f/6,5f/6,1f} };
            g.FillPath(brush,path);
        }
        float x=Math.Max(6,Math.Min(Width-7,(float)s*(Width-1)));
        float y=Math.Max(6,Math.Min(area.Height-7,(float)(1-v)*(area.Height-1)));
        float hue=Math.Max(7,Math.Min(Width-8,(float)h*(Width-1)/359));
        using (var edge=new Pen(Color.FromArgb(110,0,0,0),3.7f))
        using (var marker=new Pen(Color.White,2))
        {
            g.DrawEllipse(edge,x-5,y-5,10,10);
            g.DrawEllipse(marker,x-5,y-5,10,10);
            g.DrawEllipse(edge,hue-6,Height-14,12,12);
            g.DrawEllipse(marker,hue-6,Height-14,12,12);
        }
    }
    void Drag(Point p){double x=Math.Max(0,Math.Min(1,p.X/(double)Math.Max(1,Width-1)));if(hueDrag)h=x*359;else{s=x;v=1-Math.Max(0,Math.Min(1,p.Y/(double)Math.Max(1,Height-26)));}Invalidate();if(Changed!=null)Changed(RGB(h,s,v));}
    protected override void OnMouseDown(MouseEventArgs e){if(e.Button!=MouseButtons.Left)return;Capture=true;hueDrag=e.Y>=Height-18;Drag(e.Location);}
    protected override void OnMouseMove(MouseEventArgs e){if(Capture)Drag(e.Location);}
    protected override void OnMouseUp(MouseEventArgs e){Capture=false;}
}
// Five hardware brightness levels, with the same keyboard controls as a slider.
internal sealed class BrightnessSlider : Control
{
    int level;
    public event EventHandler ValueChanged;
    public int Value
    {
        get { return level; }
        set
        {
            int next = Math.Max(0,Math.Min(4,value));
            if (next == level) return;
            level=next;
            Invalidate();
            if (ValueChanged!=null) ValueChanged(this,EventArgs.Empty);
        }
    }

    public BrightnessSlider()
    {
        DoubleBuffered=true;
        ResizeRedraw=true;
        Cursor=Cursors.Hand;
        AccessibleName="Jasność podświetlenia";
        AccessibleRole=AccessibleRole.Slider;
        TabStop=true;
    }

    void Drag(int x) { Value=(int)Math.Round((x-8)*4.0/Math.Max(1,Width-16)); }
    protected override void OnMouseDown(MouseEventArgs e)
    {
        if (e.Button!=MouseButtons.Left) return;
        Focus();
        Capture=true;
        Drag(e.X);
    }
    protected override void OnMouseMove(MouseEventArgs e) { if(Capture) Drag(e.X); }
    protected override void OnMouseUp(MouseEventArgs e) { Capture=false; }
    protected override bool IsInputKey(Keys k)
    {
        return k==Keys.Left || k==Keys.Right || k==Keys.Up || k==Keys.Down || base.IsInputKey(k);
    }
    protected override void OnKeyDown(KeyEventArgs e)
    {
        if (e.KeyCode==Keys.Left || e.KeyCode==Keys.Down) Value--;
        if (e.KeyCode==Keys.Right || e.KeyCode==Keys.Up) Value++;
        if (e.KeyCode==Keys.Home) Value=0;
        if (e.KeyCode==Keys.End) Value=4;
    }
    protected override void OnGotFocus(EventArgs e) { base.OnGotFocus(e); Invalidate(); }
    protected override void OnLostFocus(EventArgs e) { base.OnLostFocus(e); Invalidate(); }
    protected override void OnPaint(PaintEventArgs e)
    {
        if (Width<20) return;
        Graphics g=e.Graphics;
        g.SmoothingMode=SmoothingMode.AntiAlias;
        int y=Height/2, x=8+(Width-16)*Value/4;
        using (var track=new Pen(Theme.Line,6))
        {
            track.StartCap=track.EndCap=LineCap.Round;
            g.DrawLine(track,8,y,Width-8,y);
            track.Color=Color.FromArgb(125,119,255);
            if (Value>0) g.DrawLine(track,8,y,x,y);
        }
        g.FillEllipse(Brushes.White,x-6,y-6,12,12);
        if (Focused && ShowFocusCues) g.DrawEllipse(Pens.White,x-8,y-8,16,16);
    }
}

internal sealed class Lighting : UserControl
{
    readonly Keyboard k;
    readonly int profile;
    readonly KeyDeck board = new KeyDeck();
    readonly KeyDeck miniature;
    readonly ComboBox modes = new StudioSelect(), slots = new StudioSelect();
    readonly BrightnessSlider level = new BrightnessSlider();
    readonly Label pct = Theme.Label("",10,Theme.Ink,true);
    readonly Label key = Theme.Label("",9,Theme.Muted);
    readonly Label hex = Theme.Label("",11,Theme.Ink,true);
    readonly Panel sample = new Panel();
    readonly Spectrum picker = new Spectrum();
    readonly NumericUpDown[] rgb = new NumericUpDown[3];
    readonly StudioButton apply = new StudioButton { Text="Zastosuj na klawiaturze", Primary=true };
    readonly Action<string> report;
    byte[] settings, first, second, rg, blue;
    int previousSlot;
    bool loading, dirty;
    Color solid;

    public bool CanLeave()
    {
        return !dirty || MessageBox.Show(this,"Odrzucić niezapisane zmiany podświetlenia?",
            Theme.ProductName,MessageBoxButtons.YesNo,MessageBoxIcon.Question) == DialogResult.Yes;
    }

    public Lighting(Keyboard dev, int p, Action<string> status, KeyDeck mini)
    {
        k=dev;
        profile=p;
        report=status;
        miniature=mini;
        Dock=DockStyle.Fill;
        BackColor=Theme.Bg;
        modes.Items.AddRange(new[]{"Fala","Cykl kolorów","Losowy","Oddychanie","Ślad","Stały kolor","Spirala",
            "Gwiazda","Rzeka","Kręgi","Reakcja","Rozbłysk","Sinusoida","Deszcz","Własny efekt"});
        for (int i=1;i<=5;i++) slots.Items.Add("Cust"+i);
        foreach (var c in new[]{modes,slots})
        {
            c.DropDownStyle=ComboBoxStyle.DropDownList;
            Theme.Combo(c);
        }
        board.Dock=DockStyle.Fill;
        board.BackColor=Theme.Bg;
        Controls.Add(board);
        Controls.Add(BuildPanel());
        board.Pick=delegate { Display(); };
        board.Led=delegate(string id) { return Preview(id); };
        miniature.Led=board.Led;
        picker.Changed=delegate(Color c) { Edit(c,false); };
        apply.Click+=delegate
        {
            try
            {
                Apply();
                report("Klawiatura potwierdziła zapis podświetlenia w profilu "+profile+".");
            }
            catch(Exception e) { report(e.Message); }
        };
        modes.SelectedIndexChanged+=delegate
        {
            if (loading) return;
            dirty=true;
            loading=true;
            level.Value=settings[10+modes.SelectedIndex];
            loading=false;
            Display();
        };
        slots.SelectedIndexChanged+=delegate
        {
            if (loading) return;
            try
            {
                if ((!rg.SequenceEqual(first) || !blue.SequenceEqual(second)) && !CanLeave())
                {
                    RestoreSlot();
                    return;
                }
                ReadSlot();
                dirty=true;
                Display();
            }
            catch (Exception e) { RestoreSlot(); report(e.Message); }
        };
        level.ValueChanged+=delegate
        {
            if (loading) return;
            dirty=true;
            RefreshLights();
        };
        LoadHardware();
    }

    void RestoreSlot()
    {
        loading=true;
        slots.SelectedIndex=previousSlot;
        loading=false;
    }

    Control BuildPanel()
    {
        var bottom = new Panel { Dock=DockStyle.Bottom,Height=232,BackColor=Theme.Bg };
        bottom.Paint+=delegate(object sender, PaintEventArgs e)
        {
            e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;
            using (var p=Theme.Rounded(bottom.ClientRectangle,14))
            using (var brush=new SolidBrush(Theme.Surface)) e.Graphics.FillPath(brush,p);
        };
        var effectTitle=Theme.Label("Efekt podświetlenia",10,Theme.Ink,true);
        var paletteTitle=Theme.Label("Paleta",10,Theme.Ink,true);
        var brightness=Theme.Label("Jasność",9,Theme.Muted);
        var colorTitle=Theme.Label("Kolor RGB",10,Theme.Ink,true);
        var chips=new SoftPanel { BackColor=Theme.ControlBg };
        Theme.RoundControl(chips,9);
        Theme.RoundControl(sample,6);
        sample.Width=23;
        sample.Height=23;
        sample.Location=new Point(10,9);
        hex.Location=new Point(41,9);
        chips.Controls.AddRange(new Control[]{sample,hex});
        var swatches=new Panel();
        Color[] colors={Color.FromArgb(255,60,65),Color.FromArgb(255,126,37),Color.Gold,Color.LimeGreen,
            Color.SpringGreen,Color.DeepSkyBlue,Color.Blue,Color.FromArgb(180,0,255),Color.DeepPink,Color.White,Color.Black};
        foreach (Color swatch in colors)
        {
            Color chosen=swatch;
            var dot=new PaletteChip { FlatStyle=FlatStyle.Flat, Cursor=Cursors.Hand, Size=new Size(21,21),
                BackColor=chosen, AccessibleName=ColorTranslator.ToHtml(chosen) };
            dot.FlatAppearance.BorderSize=0;
            dot.Click+=delegate { Edit(chosen,true); };
            swatches.Controls.Add(dot);
        }
        Panel[] channels=new Panel[3];
        for (int i=0;i<3;i++)
        {
            var line=new SoftPanel { Size=new Size(84,32), BackColor=Theme.ControlBg };
            var channel=Theme.Label("RGB".Substring(i,1),9,Theme.Muted,true);
            channel.Location=new Point(6,7);
            var input=new NumericUpDown { Maximum=255,Width=55,BackColor=Theme.ControlBg,ForeColor=Theme.Ink,
                BorderStyle=BorderStyle.None,TextAlign=HorizontalAlignment.Center,Location=new Point(24,7),
                AccessibleName=new[]{"Czerwony","Zielony","Niebieski"}[i] };
            foreach (Control part in input.Controls)
            {
                if (part is TextBox) continue;
                part.Paint+=delegate(object sender,PaintEventArgs e)
                {
                    Control arrows=(Control)sender;
                    int x=arrows.Width/2, y=arrows.Height/2;
                    e.Graphics.Clear(Theme.ControlBg);
                    e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;
                    using (var pen=new Pen(Theme.Muted,1.3f))
                    {
                        e.Graphics.DrawLines(pen,new[]{new Point(x-3,y-3),new Point(x,y-6),new Point(x+3,y-3)});
                        e.Graphics.DrawLines(pen,new[]{new Point(x-3,y+3),new Point(x,y+6),new Point(x+3,y+3)});
                    }
                };
            }
            rgb[i]=input;
            input.ValueChanged+=delegate
            {
                if (!loading) Edit(Color.FromArgb((int)rgb[0].Value,(int)rgb[1].Value,(int)rgb[2].Value),true);
            };
            Theme.RoundControl(line,8);
            channels[i]=line;
            line.Controls.AddRange(new Control[]{channel,input});
            bottom.Controls.Add(line);
        }
        foreach (Control element in new Control[]{effectTitle,paletteTitle,brightness,pct,key,colorTitle,level,swatches,apply})
            element.BackColor=Theme.Surface;
        picker.BackColor=Theme.Surface;
        bottom.Controls.AddRange(new Control[]{effectTitle,modes,brightness,pct,level,apply,
            paletteTitle,slots,key,chips,colorTitle,picker,swatches});
        bottom.Resize+=delegate
        {
            int width=bottom.ClientSize.Width;
            int pad=width<780?16:24;
            int firstWidth=Math.Max(174,(int)(width*.29f)-pad);
            int secondX=firstWidth+2*pad;
            int paletteWidth=Math.Max(118,(int)(width*.205f)-pad);
            int colorX=secondX+paletteWidth+pad;
            int available=width-pad-colorX;
            effectTitle.Location=new Point(pad,17);
            modes.SetBounds(pad,46,firstWidth,32);
            brightness.Location=new Point(pad,99);
            pct.Location=new Point(pad+firstWidth-44,97);
            level.SetBounds(pad,121,firstWidth,26);
            apply.SetBounds(pad,174,firstWidth,40);
            paletteTitle.Location=new Point(secondX,17);
            slots.SetBounds(secondX,46,paletteWidth,32);
            key.Location=new Point(secondX,99);
            chips.SetBounds(secondX,124,paletteWidth,41);
            colorTitle.Location=new Point(colorX,17);
            picker.SetBounds(colorX,46,Math.Max(96,available-102),123);
            for (int i=0;i<3;i++) channels[i].Location=new Point(width-pad-84,46+i*44);
            swatches.SetBounds(colorX,188,available,24);
            for (int i=0;i<colors.Length;i++)
                swatches.Controls[i].Location=new Point(i*(available-22)/(colors.Length-1),0);
        };
        return bottom;
    }

    void RefreshLights()
    {
        pct.Text=(level.Value*25)+"%";
        miniature.Brightness=board.Brightness=level.Value;
        board.Invalidate();
        miniature.Invalidate();
    }

    void Fields(Color c,bool spectrum)
    {
        loading=true;
        try
        {
            rgb[0].Value=c.R;
            rgb[1].Value=c.G;
            rgb[2].Value=c.B;
            sample.BackColor=c;
            hex.Text=string.Format("#{0:X2}{1:X2}{2:X2}",c.R,c.G,c.B);
            if (spectrum) picker.Set(c);
        }
        finally { loading=false; }
    }

    void Display()
    {
        slots.Enabled=modes.SelectedIndex==14;
        key.Text=slots.Enabled?"Klawisz "+KeyDeck.KeyName(board.Selected):"Kolor efektu";
        Fields(Preview(board.Selected),true);
        RefreshLights();
    }

    void Edit(Color c,bool sync)
    {
        if (loading) return;
        if (modes.SelectedIndex==14)
        {
            int i=Array.IndexOf(Matrix.Names,board.Selected);
            rg[8+i]=c.R;
            rg[104+i]=c.G;
            blue[8+i]=c.B;
        }
        else solid=c;
        dirty=true;
        Fields(c,sync);
        RefreshLights();
    }

    void ReadSlot(){int n=slots.SelectedIndex+1;byte[] a=k.Block(10,profile,n,1),b=k.Block(10,profile,n,2);first=a;second=b;rg=(byte[])a.Clone();blue=(byte[])b.Clone();previousSlot=n-1;}
    void LoadHardware(){loading=true;try{settings=k.Read(profile);modes.SelectedIndex=settings[9];slots.SelectedIndex=Math.Max(0,Math.Min(4,settings[53]-1));ReadSlot();level.Value=Math.Min(4,(int)settings[10+settings[9]]);solid=Color.FromArgb(settings[59],settings[67],settings[75]);dirty=false;}finally{loading=false;}Display();}
    Color Preview(string id){if(modes.SelectedIndex!=14||rg==null)return solid;int i=Array.IndexOf(Matrix.Names,id);return i<0?Color.Black:Color.FromArgb(rg[8+i],rg[104+i],blue[8+i]);}
    public void Apply(){
        int e=modes.SelectedIndex,n=slots.SelectedIndex+1;byte[] current=k.Read(profile);if(!settings.SequenceEqual(current))throw new IOException("Profil zmienił się. Odśwież ustawienia.");
        byte[] cfg=(byte[])current.Clone();cfg[9]=(byte)e;cfg[10+e]=(byte)level.Value;cfg[53]=(byte)(e==14?n:0);
        if(e!=14 && solid.ToArgb()!=Color.FromArgb(current[59],current[67],current[75]).ToArgb()){cfg[59]=solid.R;cfg[67]=solid.G;cfg[75]=solid.B;cfg[38+e]=0;}
        k.ShowProfile(profile);
        if(e==14)k.WritePalette(profile,n,first,second,rg,blue,cfg);else k.Write(cfg);
        byte[] check=k.Read(profile);
        foreach(int i in new[]{9,10+e,53,59,67,75})if(check[i]!=cfg[i])throw new IOException("Klawiatura nie potwierdziła ustawień RGB.");
        if(e==14 && (!k.Block(10,profile,n,1).Skip(8).Take(192).SequenceEqual(rg.Skip(8).Take(192))||!k.Block(10,profile,n,2).Skip(8).Take(192).SequenceEqual(blue.Skip(8).Take(192))))throw new IOException("Nie potwierdzono palety RGB.");
        LoadHardware();
    }
}

