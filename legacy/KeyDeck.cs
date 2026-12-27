using System;
using System.Collections.Generic;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Globalization;
using System.Runtime.InteropServices;
using System.Windows.Forms;

// The positions, hit areas and lighting use the same ANSI switch grid (1 unit = one switch).
internal sealed class KeyDeck : Control
{
    sealed class Key
    {
        public string Id, Label;
        public RectangleF R;
        public Color? Light;
    }

    const float NavX = 15.18f;
    const float TopGap = 1.22f;
    const float GridWidth = NavX + 3;
    const float GridHeight = TopGap + 5;
    const float Rim = .46f;
    readonly List<Key> caps = new List<Key>();
    public string Selected = "KeyA";
    public Action<string> Pick;
    public Func<string, Color?> Led;
    public int Brightness = 4;
    public static string KeyName(string id)
    {
        if (id.StartsWith("Key")) return id.Substring(3);
        if (id.StartsWith("Digit")) return id.Substring(5);
        switch (id)
        {
            case "Custom_Fnkey": return "Fn";
            case "ControlLeft": return "L. Ctrl";
            case "ControlRight": return "P. Ctrl";
            case "ShiftLeft": return "L. Shift";
            case "ShiftRight": return "P. Shift";
            case "AltLeft": return "L. Alt";
            case "AltRight": return "P. Alt";
            case "MetaLeft": return "Win";
            case "BracketLeft": return "[";
            case "BracketRight": return "]";
            case "Semicolon": return ";";
            case "Quote": return "'";
            case "Backslash": return "\\";
            case "Backquote": return "`";
            case "Comma": return ",";
            case "Period": return ".";
            case "Slash": return "/";
            case "Space": return "Spacja";
            case "ArrowUp": return "↑";
            case "ArrowDown": return "↓";
            case "ArrowLeft": return "←";
            case "ArrowRight": return "→";
            default: return id;
        }
    }
    string hover;
    Bitmap image;
    int cachedLevel;
    Color cachedBackground;

    public KeyDeck()
    {
        DoubleBuffered = true;
        ResizeRedraw = true;
        TabStop = true;
        AccessibleName = "Dark Project Delta, 87 klawiszy ANSI";
        Row(0, 0, "Escape:Esc");
        Row(2, 0, "F1 F2 F3 F4");
        Row(6.5f, 0, "F5 F6 F7 F8");
        Row(11, 0, "F9 F10 F11 F12");
        Row(NavX, 0, "PrintScreen:Print ScrollLock:Scroll Pause");
        Row(0, TopGap, "Backquote:`~ Digit1:1! Digit2:2@ Digit3:3# Digit4:4$ Digit5:5% Digit6:6^ Digit7:7& Digit8:8* Digit9:9( Digit0:0) Minus:-_ Equal:=+ Backspace:←:2");
        Row(NavX, TopGap, "Insert:Ins Home PageUp:PgUp");
        Row(0, TopGap + 1, "Tab:Tab:1.5 KeyQ:Q KeyW:W KeyE:E KeyR:R KeyT:T KeyY:Y KeyU:U KeyI:I KeyO:O KeyP:P BracketLeft:[{ BracketRight:]} Backslash:\\|:1.5");
        Row(NavX, TopGap + 1, "Delete:Del End PageDown:PgDn");
        Row(0, TopGap + 2, "CapsLock:Caps:1.75 KeyA:A KeyS:S KeyD:D KeyF:F KeyG:G KeyH:H KeyJ:J KeyK:K KeyL:L Semicolon:; Quote:'\" Enter:Enter:2.25");
        Row(0, TopGap + 3, "ShiftLeft:Shift:2.25 KeyZ:Z KeyX:X KeyC:C KeyV:V KeyB:B KeyN:N KeyM:M Comma:,< Period:.> Slash:/? ShiftRight:Shift:2.75");
        Row(NavX + 1, TopGap + 3, "ArrowUp:▲");
        Row(0, TopGap + 4, "ControlLeft:Ctrl:1.25 MetaLeft:Win:1.25 AltLeft:Alt:1.20 Space:Space:6.35 AltRight:Alt:1.20 Custom_Fnkey:Fn:1.25 Menu:Menu:1.25 ControlRight:Ctrl:1.25");
        Row(NavX, TopGap + 4, "ArrowLeft:◀ ArrowDown:▼ ArrowRight:▶");
    }

    void Row(float x, float y, string entries)
    {
        foreach (string entry in entries.Split(' '))
        {
            string[] parts = entry.Split(':');
            float width = parts.Length == 3 ? float.Parse(parts[2], CultureInfo.InvariantCulture) : 1;
            string label = parts.Length > 1 ? parts[1] : parts[0];
            if (parts[0] == "Semicolon") label = ";:";
            caps.Add(new Key { Id = parts[0], Label = label, R = new RectangleF(x, y, width, 1) });
            x += width;
        }
    }

    float Unit
    {
        get
        {
            float horizontal = Width * (Width < 360 ? .98f : .96f) / (GridWidth + 2 * Rim);
            return Math.Min(horizontal, Height / (GridHeight + 2 * Rim + .56f));
        }
    }

    RectangleF Box(Key key)
    {
        float u = Unit;
        return new RectangleF((Width - GridWidth*u)/2 + u*key.R.X,
            (Height - GridHeight*u)/2 + u*(key.R.Y - .06f), key.R.Width*u, u);
    }

    string Hit(Point point)
    {
        foreach (Key key in caps)
            if (Box(key).Contains(point)) return key.Id;
        return null;
    }

    protected override void OnMouseMove(MouseEventArgs e)
    {
        string id = Hit(e.Location);
        if (hover == id) return;
        hover = id;
        Cursor = id == null ? Cursors.Default : Cursors.Hand;
        Invalidate();
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        hover = null;
        Invalidate();
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        if (e.Button != MouseButtons.Left) return;
        Focus();
        SelectKey(Hit(e.Location));
    }

    void SelectKey(string id)
    {
        if (id == null) return;
        Selected = id;
        Invalidate();
        if (Pick != null) Pick(id);
    }

    protected override bool IsInputKey(Keys k)
    {
        return k == Keys.Left || k == Keys.Right || k == Keys.Up || k == Keys.Down || base.IsInputKey(k);
    }

    protected override void OnKeyDown(KeyEventArgs e)
    {
        int i = caps.FindIndex(k => k.Id == Selected);
        if (i < 0) return;
        if (e.KeyCode == Keys.Left || e.KeyCode == Keys.Right)
        {
            int step = e.KeyCode == Keys.Left ? -1 : 1;
            SelectKey(caps[(i + caps.Count + step) % caps.Count].Id);
        }
        else if (e.KeyCode == Keys.Up || e.KeyCode == Keys.Down)
        {
            Key best = null;
            float score = float.MaxValue;
            foreach (Key k in caps)
            {
                float dy = k.R.Y - caps[i].R.Y;
                if ((e.KeyCode == Keys.Down ? dy : -dy) <= 0) continue;
                float distance = Math.Abs(dy)*12 + Math.Abs(k.R.X - caps[i].R.X);
                if (distance < score) { score = distance; best = k; }
            }
            if (best != null) SelectKey(best.Id);
        }
    }

    static RectangleF Inset(RectangleF r, float d)
    {
        r.Inflate(-d, -d);
        return r;
    }

    static GraphicsPath Round(RectangleF r, float radius)
    {
        float d = Math.Min(radius * 2, Math.Min(r.Width, r.Height));
        GraphicsPath p = new GraphicsPath();
        p.AddArc(r.X, r.Y, d, d, 180, 90);
        p.AddArc(r.Right-d, r.Y, d, d, 270, 90);
        p.AddArc(r.Right-d, r.Bottom-d, d, d, 0, 90);
        p.AddArc(r.X, r.Bottom-d, d, d, 90, 90);
        p.CloseFigure();
        return p;
    }

    static void Fill(Graphics g, RectangleF r, float radius, Color top, Color bottom)
    {
        using (var shape = Round(r, radius))
        using (var brush = new LinearGradientBrush(r, top, bottom, 90f))
            g.FillPath(brush, shape);
    }

    static void Outline(Graphics g, RectangleF r, float radius, Color color, float width)
    {
        using (var shape = Round(r, radius))
        using (var pen = new Pen(color, width))
            g.DrawPath(pen, shape);
    }

    static Color Mix(Color a, Color b, float weight)
    {
        return Color.FromArgb((int)(a.R+(b.R-a.R)*weight),
            (int)(a.G+(b.G-a.G)*weight), (int)(a.B+(b.B-a.B)*weight));
    }

    // Render the soft spill once per size/palette. Neighbouring LEDs add their
    // contributions in the gaps. The key faces are drawn over this light map.
    void DrawGlow(Graphics g, RectangleF frame, float power)
    {
        const int density = 28;
        int width = (int)Math.Ceiling((GridWidth+2*Rim)*density);
        int height = (int)Math.Ceiling((GridHeight+2*Rim)*density);
        int[] pixels = new int[width * height];
        foreach (Key key in caps)
        {
            if (!key.Light.HasValue || power <= 0) continue;
            Color c = key.Light.Value;
            int left = (int)((key.R.Left+Rim)*density);
            int top = (int)((key.R.Top+Rim)*density);
            float half = key.R.Width * .5f;
            int right = (int)Math.Ceiling((key.R.Right+Rim)*density);
            int spread = (int)(.39f*density);
            for (int y = top-spread; y <= top+density+spread; y++)
            {
                float dy = Math.Abs((y+.5f)/density - key.R.Y - Rim - .53f) - .36f;
                for (int x = left-spread; x <= right+spread; x++)
                {
                    float dx = Math.Abs((x+.5f)/density - key.R.X - Rim - half) - half + .13f;
                    float dist = (float)Math.Sqrt(Math.Max(0,dx)*Math.Max(0,dx) + Math.Max(0,dy)*Math.Max(0,dy));
                    float gap = Math.Max(0,dist-.093f);
                    float strength = power*(.51f/(1+gap*gap*580) + .105f/(1+gap*gap*82));
                    int index = y*width+x;
                    int old = pixels[index];
                    int red = Math.Min(255, ((old>>16)&255) + (int)(c.R*strength));
                    int green = Math.Min(255, ((old>>8)&255) + (int)(c.G*strength));
                    int blue = Math.Min(255, (old&255) + (int)(c.B*strength));
                    int alpha = Math.Min(255, (int)((uint)old>>24) + (int)(255*strength));
                    pixels[index] = (alpha<<24) | (red<<16) | (green<<8) | blue;
                }
            }
        }
        using (var map = new Bitmap(width, height, PixelFormat.Format32bppPArgb))
        {
            var area = new Rectangle(0,0,width,height);
            BitmapData data = map.LockBits(area, ImageLockMode.WriteOnly, map.PixelFormat);
            try { Marshal.Copy(pixels, 0, data.Scan0, pixels.Length); }
            finally { map.UnlockBits(data); }
            var saved = g.Save();
            using (var clip = Round(frame, Unit*.55f)) g.SetClip(clip);
            g.InterpolationMode = InterpolationMode.HighQualityBilinear;
            g.DrawImage(map, frame.Left, frame.Top, width*Unit/density, height*Unit/density);
            g.Restore(saved);
        }
    }

    void DrawFrame(Graphics g, float u, float power)
    {
        RectangleF frame = Inset(new RectangleF(Box(caps[0]).Location, new SizeF(GridWidth*u, GridHeight*u)), -Rim*u);
        RectangleF shadow = frame;
        shadow.Offset(0, u*.16f);
        for (int i = 8; i >= 1; i--)
            Fill(g, Inset(shadow, -u*.025f*i), u*.65f, Color.FromArgb(8,0,0,0), Color.FromArgb(21,0,0,0));
        Fill(g, shadow, u*.6f, Color.FromArgb(67,66,69), Color.FromArgb(44,44,47));
        Fill(g, frame, u*.58f, Color.FromArgb(184,183,181), Color.FromArgb(95,94,96));
        frame = Inset(frame,u*.025f);
        Fill(g, frame, u*.56f, Color.FromArgb(135,134,132), Color.FromArgb(96,95,96));
        using (var shape = Round(frame,u*.56f))
        using (var shine = new LinearGradientBrush(frame, Color.FromArgb(13,255,255,255), Color.FromArgb(45,0,0,0), 16f))
            g.FillPath(shine,shape);

        foreach (Key key in caps)
            Fill(g, Inset(Box(key), -.012f*u), u*.065f, Color.FromArgb(29,29,32), Color.FromArgb(38,36,39));
        DrawGlow(g, Inset(frame,-u*.025f), power);
        RectangleF first = Box(caps[0]);
        for (int i = 0; i < 3; i++)
        {
            var slot = new RectangleF(first.Right+u*.305f, first.Y+u*(.17f+i*.29f), u*.39f, u*.092f);
            Fill(g, slot, u*.048f, Color.FromArgb(35,34,40),Color.FromArgb(66,63,71));
            if (i == 2 && power > 0 && caps[0].Light.HasValue)
                Fill(g, Inset(slot,u*.014f), u*.04f, Color.FromArgb(142,73,118), Color.FromArgb(217,118,180));
        }
    }

    static void Legend(Graphics g, Key key, RectangleF face, float unit, Font normal, Font small, Font letters, Color ink)
    {
        if (unit < 15) return;
        float x = face.X+face.Width/2, y = face.Y+unit*.205f;
        using (var brush = new SolidBrush(ink))
        using (var pen = new Pen(ink, Math.Max(1f, unit*.032f)))
        {
            float a = unit*.086f;
            switch (key.Id)
            {
                case "Space":
                    // Subtle milled diagonal stripes at the right edge of the spacebar.
                    using (var mark = new Pen(Color.FromArgb(42,160,154,149),unit*.017f))
                        for (int i = 0; i < 4; i++)
                        {
                            float origin = face.Right-unit*(.39f+i*.12f);
                            g.DrawLine(mark, origin,y+.015f*unit,origin-unit*.29f,y+unit*.34f);
                        }
                    return;
                case "MetaLeft":
                    for (int row = -1; row <= 0; row++)
                        for (int col = -1; col <= 0; col++)
                            g.FillRectangle(brush, x+col*a*1.26f, y+row*a*1.26f, a,a);
                    return;
                case "Custom_Fnkey":
                    for (int i = -2; i <= 2; i++)
                    {
                        float h = (1.55f-Math.Abs(i)*.45f)*a;
                        g.DrawLine(pen,x+i*.62f*a,y-h,x+i*.62f*a,y+h);
                    }
                    return;
                case "Menu":
                    for (int i = -1; i <= 1; i++) g.DrawLine(pen,x-a,y+i*a*.8f,x+a*.6f,y+i*a*.8f);
                    g.DrawLine(pen, x+a*.35f,y,x+1.35f*a,y+a);
                    return;
                case "Backspace":
                    g.DrawLine(pen,x-1.6f*a,y,x+1.6f*a,y);
                    g.DrawLines(pen, new[]{new PointF(x-.8f*a,y-.65f*a),new PointF(x-1.6f*a,y),new PointF(x-.8f*a,y+.65f*a)});
                    return;
            }

            bool isLetter = key.Id.StartsWith("Key", StringComparison.Ordinal);
            bool isAlt = key.Id == "AltLeft" || key.Id == "AltRight";
            Font f = isLetter || isAlt ? letters : (key.Label.Length >= 4 ? small : normal);
            using (var format = new StringFormat(StringFormat.GenericTypographic))
            {
                format.Alignment = StringAlignment.Center;
                format.LineAlignment = StringAlignment.Center;
                if (key.Light.HasValue)
                {
                    using (var aura = new SolidBrush(Color.FromArgb(62,ink)))
                        for (int j = 0; j < 4; j++)
                            g.DrawString(key.Label, f, aura, x+(j==0?-1:j==1?1:0), y+(j==2?-1:j==3?1:0),format);
                }
                g.DrawString(key.Label,f,brush,x,y,format);
            }
        }
    }

    void DrawKey(Graphics g, Key key, float u, float power, Font normal, Font small, Font letters)
    {
        RectangleF cell = Box(key);
        Color led = key.Light.GetValueOrDefault();
        float light = key.Light.HasValue ? power : 0;
        bool modifier = key.R.Width > 1 || key.R.X >= NavX;
        Color face = modifier ? Color.FromArgb(66,65,66) : Color.FromArgb(42,41,44);
        if (key.Id == "Escape") face = Color.FromArgb(141,32,40);
        if (key.Id == "Space") face = Color.FromArgb(29,28,31);
        RectangleF shell = Inset(cell, .027f*u);
        shell.Y -= .008f*u;
        shell.Height -= .008f*u;
        Fill(g, shell, u*.12f, Mix(face, led, light*.24f),Mix(face,led,light*.43f));
        RectangleF wall = Inset(shell,u*.015f);
        wall.Height -= u*.023f;
        Fill(g, wall, u*.115f, Mix(face,Color.Black,.24f),Mix(Color.FromArgb(27,26,29),led,light*.13f));
        RectangleF top = Inset(wall,u*.047f);
        top.Y -= u*.042f;
        top.Height -= u*.024f;
        Color topEdge = Mix(face,Color.White,.065f);
        Fill(g,top,u*.116f,topEdge,Mix(face,Color.Black,.14f));
        Outline(g,top,u*.116f,Color.FromArgb(22,255,255,255),u*.012f);
        Color ink = Color.FromArgb(183,182,189);
        if (key.Light.HasValue)
        {
            Color dim = Color.FromArgb(118,117,122);
            Color lit = led.GetBrightness() < .045f ? dim : Mix(led, Color.White, .32f);
            ink = Mix(dim,lit,Math.Min(1,light*1.42f));
        }
        if (key.Id == "Escape") ink = Mix(ink, Color.White, .37f);
        Legend(g,key,top,u,normal,small,letters,ink);
    }

    void Render(Graphics g)
    {
        g.Clear(BackColor);
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;
        float u = Unit;
        float power = (float)Math.Sqrt(Math.Max(0,Math.Min(4,Brightness)) / 4.0);
        DrawFrame(g,u,power);
        using (var letters = new Font("Segoe UI",Math.Max(6,u*.259f),FontStyle.Bold,GraphicsUnit.Pixel))
        using (var normal = new Font("Segoe UI",u*.226f,FontStyle.Bold,GraphicsUnit.Pixel))
        using (var small = new Font("Segoe UI",u*.204f,FontStyle.Bold,GraphicsUnit.Pixel))
            foreach (Key key in caps) DrawKey(g,key,u,power,normal,small,letters);
    }

    protected override void OnPaint(PaintEventArgs e)
    {
        if (Unit < 3) return;
        bool changed = image == null || image.Size != Size || Brightness != cachedLevel || cachedBackground != BackColor;
        foreach (Key key in caps)
        {
            Color? color = Led == null ? null : Led(key.Id);
            if (key.Light != color) changed = true;
            key.Light = color;
        }
        if (changed)
        {
            if (image != null) image.Dispose();
            image = new Bitmap(Width, Height, PixelFormat.Format32bppPArgb);
            using (Graphics g = Graphics.FromImage(image)) Render(g);
            cachedLevel = Brightness;
            cachedBackground = BackColor;
        }
        e.Graphics.DrawImageUnscaled(image,0,0);
        if (!Enabled) return;
        e.Graphics.SmoothingMode = SmoothingMode.AntiAlias;
        foreach (Key key in caps)
        {
            bool selected = key.Id == Selected;
            if (!selected && key.Id != hover) continue;
            RectangleF border = Inset(Box(key),Unit*.045f);
            if (selected) Outline(e.Graphics,border,Unit*.125f,Color.FromArgb(210,24,23,36),Math.Max(3,Unit*.092f));
            Outline(e.Graphics,border,Unit*.125f,Color.FromArgb(selected?255:145,255,255,255),selected?Math.Max(1.7f,Unit*.045f):1.2f);
        }
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing && image != null) image.Dispose();
        base.Dispose(disposing);
    }
}
