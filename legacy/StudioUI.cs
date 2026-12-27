using System;
using System.Drawing;
using System.Drawing.Drawing2D;
using System.Linq;
using System.Windows.Forms;
using System.Collections.Generic;

internal static class Theme
{
    internal const string ProductName = "Dark Project ALU87B Delta";
    internal static readonly Color Bg = Color.FromArgb(25, 26, 30);
    internal static readonly Color Surface = Color.FromArgb(32, 33, 39);
    internal static readonly Color Rail = Color.FromArgb(19, 20, 24);
    internal static readonly Color ControlBg = Color.FromArgb(43, 45, 54);
    internal static readonly Color Line = Color.FromArgb(55, 57, 68);
    internal static readonly Color Ink = Color.FromArgb(244, 245, 249);
    internal static readonly Color Muted = Color.FromArgb(174, 178, 193);
    internal static readonly Color Accent = Color.FromArgb(93, 88, 232);
    internal static readonly Color Lilac = Color.FromArgb(173, 168, 255);

    internal static void RoundControl(Control control, int radius)
    {
        EventHandler update = delegate
        {
            if (control.Width < 2 || control.Height < 2) return;
            int corner = Math.Min(radius,Math.Min(control.Width,control.Height)/2);
            using (var path = Rounded(control.ClientRectangle,corner))
            {
                Region old = control.Region;
                control.Region = new Region(path);
                if (old != null) old.Dispose();
            }
        };
        control.SizeChanged += update;
        update(control,EventArgs.Empty);
    }

    public static Label Label(string t, float size, Color c, bool bold = false)
    {
        return new Label { Text = t, AutoSize = true, ForeColor = c,
            Font = new Font(bold ? "Segoe UI Semibold" : "Segoe UI",size),
            Margin = new Padding(0,0,8,7), UseMnemonic = false };
    }

    public static void Button(Button b, bool primary = false)
    {
        RoundControl(b,7);
        b.AutoSize = true;
        b.FlatStyle = FlatStyle.Flat;
        b.FlatAppearance.BorderSize = 0;
        b.BackColor = primary ? Accent : ControlBg;
        b.ForeColor = Ink;
        b.Padding = new Padding(10,4,10,4);
        b.Cursor = Cursors.Hand;
        b.Margin = new Padding(1,2,6,2);
    }

    // Keep the native combo box for typing, keyboard navigation and accessibility.
    public static void Combo(ComboBox c)
    {
        c.FlatStyle = FlatStyle.Flat;
        c.BackColor = ControlBg;
        c.ForeColor = Ink;
        c.IntegralHeight = false;
        c.MaxDropDownItems = 12;
        if (c.DropDownStyle != ComboBoxStyle.DropDownList) return;
        c.DrawMode = DrawMode.OwnerDrawFixed;
        c.ItemHeight = 28;
        c.DropDownHeight = 315;
        c.DrawItem += delegate(object sender, DrawItemEventArgs e)
        {
            if (e.Index < 0) return;
            bool listItem = (e.State & DrawItemState.ComboBoxEdit) == 0;
            bool highlight = (e.State & DrawItemState.Selected) != 0 && listItem;
            using (var fill = new SolidBrush(highlight ? Accent : c.BackColor))
                e.Graphics.FillRectangle(fill, e.Bounds);
            Rectangle textArea = Rectangle.Inflate(e.Bounds, -4, 0);
            TextRenderer.DrawText(e.Graphics, c.GetItemText(c.Items[e.Index]), c.Font, textArea,
                c.Enabled ? Ink : Muted, TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix);
        };
        c.Cursor = Cursors.Hand;
    }

    public static FlowLayoutPanel Flow()
    {
        return new FlowLayoutPanel { AutoSize = true, WrapContents = true,
            Dock = DockStyle.Top, Padding = new Padding(0,4,0,4) };
    }

    public static Control Field(string title, Control input, int width)
    {
        Panel box = new Panel { Width = width, Height = 66, Margin = new Padding(0,4,12,5) };
        box.Controls.Add(Label(title,9,Muted));
        input.SetBounds(0,24,width,32);
        box.Controls.Add(input);
        return box;
    }

    internal static GraphicsPath Rounded(RectangleF r, float radius)
    {
        float d = radius * 2;
        GraphicsPath p = new GraphicsPath();
        p.AddArc(r.Left,r.Top,d,d,180,90);
        p.AddArc(r.Right-d,r.Top,d,d,270,90);
        p.AddArc(r.Right-d,r.Bottom-d,d,d,0,90);
        p.AddArc(r.Left,r.Bottom-d,d,d,90,90);
        p.CloseFigure();
        return p;
    }
}

// Keep the native drop-down list, keyboard navigation and value binding.
// Only paint the closed field and arrow on top of the Win32 control.
internal sealed class StudioSelect : ComboBox
{
    const int PaintMessage = 0x000F;
    const int PrintMessage = 0x0317;
    const int PrintClientMessage = 0x0318;
    bool hover;

    public StudioSelect()
    {
        Theme.RoundControl(this,8);
        DropDown += delegate { Invalidate(); };
        DropDownClosed += delegate { Invalidate(); };
        GotFocus += delegate { Invalidate(); };
        LostFocus += delegate { Invalidate(); };
        SelectedIndexChanged += delegate { Invalidate(); };
    }

    protected override void OnMouseEnter(EventArgs e)
    {
        base.OnMouseEnter(e);
        hover=true;
        Invalidate();
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        base.OnMouseLeave(e);
        hover=false;
        Invalidate();
    }

    protected override void WndProc(ref Message m)
    {
        base.WndProc(ref m);
        if (!IsHandleCreated || IsDisposed || Width<30 || Height<10) return;
        if (m.Msg==PaintMessage)
        {
            using (var g=Graphics.FromHwnd(Handle)) DrawField(g);
        }
        else if ((m.Msg==PrintClientMessage || m.Msg==PrintMessage) && m.WParam!=IntPtr.Zero)
        {
            using (var g=Graphics.FromHdc(m.WParam)) DrawField(g);
        }
    }

    void DrawField(Graphics g)
    {
        bool editable=DropDownStyle==ComboBoxStyle.DropDown;
        bool active=Focused || DroppedDown || hover;
        Color lineColor=active ? Theme.Lilac : Color.FromArgb(71,73,86);
        Color ink=Enabled ? Theme.Ink : Theme.Muted;
        var state=g.Save();
        g.SmoothingMode=SmoothingMode.AntiAlias;
        if (editable) g.ExcludeClip(new Rectangle(3,3,Width-25,Height-6));
        using (var outside = new SolidBrush(Parent == null ? Theme.Bg : Parent.BackColor))
            g.FillRectangle(outside,ClientRectangle);
        using (var field = new SolidBrush(Theme.ControlBg))
        using (var path = Theme.Rounded(new Rectangle(0,0,Width-1,Height-1),7))
            g.FillPath(field,path);
        using (var p=Theme.Rounded(new Rectangle(0,0,Width-1,Height-1),7))
        using (var outline=new Pen(lineColor,1.3f)) g.DrawPath(outline,p);
        if (!editable)
        {
            var area=new Rectangle(9,0,Width-34,Height);
            TextRenderer.DrawText(g,Text,Font,area,ink,TextFormatFlags.VerticalCenter |
                TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix | TextFormatFlags.SingleLine);
        }
        int x=Width-15, y=Height/2, step=DroppedDown ? -2 : 2;
        using (var pen=new Pen(active ? Theme.Lilac : Theme.Muted,1.7f))
        {
            pen.LineJoin=LineJoin.Round;
            g.DrawLines(pen,new[]{new Point(x-4,y-step),new Point(x,y+step),new Point(x+4,y-step)});
        }
        g.Restore(state);
    }
}

internal sealed class SoftPanel : Panel
{
    protected override void OnPaintBackground(PaintEventArgs e)
    {
        e.Graphics.Clear(Theme.Surface);
        e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;
        using (var path=Theme.Rounded(ClientRectangle,8))
        using (var brush=new SolidBrush(BackColor)) e.Graphics.FillPath(brush,path);
    }
}

internal sealed class StudioButton : Button
{
    public int Symbol = -1;
    public bool Active;
    public bool Primary;
    bool hover;

    public StudioButton()
    {
        FlatStyle = FlatStyle.Flat;
        FlatAppearance.BorderSize = 0;
        DoubleBuffered = true;
        Font = new Font("Segoe UI Semibold",10);
        Cursor = Cursors.Hand;
        Height = 40;
        Margin = Padding.Empty;
    }

    protected override void OnMouseEnter(EventArgs e) { hover = true; base.OnMouseEnter(e); Invalidate(); }
    protected override void OnMouseLeave(EventArgs e) { hover = false; base.OnMouseLeave(e); Invalidate(); }

    protected override void OnPaint(PaintEventArgs e)
    {
        Graphics g = e.Graphics;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        Color bg = Primary ? Theme.Accent : Active ? Color.FromArgb(47,45,79) : BackColor;
        if (hover) bg = ControlPaint.Light(bg,.08f);
        Color ink = Primary ? Color.White : Active ? Color.FromArgb(206,204,255) : Theme.Ink;
        using (var path = Theme.Rounded(new Rectangle(1,1,Width-2,Height-2),8))
        using (var brush = new SolidBrush(bg))
        {
            g.FillPath(brush,path);
            if (Focused && ShowFocusCues) g.DrawPath(Pens.White,path);
        }
        Rectangle area = ClientRectangle;
        var flags = TextFormatFlags.VerticalCenter | TextFormatFlags.EndEllipsis | TextFormatFlags.NoPrefix;
        if (Symbol >= 0)
        {
            var state = g.Save();
            g.TranslateTransform(14, (Height-20)/2);
            DrawSymbol(g,Symbol, Active ? Theme.Lilac : Theme.Muted);
            g.Restore(state);
            area.X += 44;
            area.Width -= 48;
        }
        else flags |= TextFormatFlags.HorizontalCenter;
        TextRenderer.DrawText(g,Text,Font,area,ink,flags);
    }

    static void DrawSymbol(Graphics g, int symbol, Color color)
    {
        using (var p = new Pen(color,1.55f))
        {
            p.StartCap = p.EndCap = LineCap.Round;
            p.LineJoin = LineJoin.Round;
            switch (symbol)
            {
                case 0:
                    using (var box = Theme.Rounded(new Rectangle(1,4,18,12),2)) g.DrawPath(p,box);
                    for (int i=0; i<4; i++) g.DrawLine(p,4+i*4,8,4.4f+i*4,8);
                    g.DrawLine(p,6,12,14,12);
                    break;
                case 1:
                    g.DrawEllipse(p,6,6,8,8);
                    for (int i=0; i<8; i++)
                    {
                        double angle = i*Math.PI/4;
                        float x = (float)Math.Cos(angle), y = (float)Math.Sin(angle);
                        g.DrawLine(p,10+7*x,10+7*y,10+9*x,10+9*y);
                    }
                    break;
                case 2:
                    g.DrawEllipse(p,2,2,16,16);
                    g.DrawEllipse(p,7,7,6,6);
                    break;
                case 3:
                    g.DrawLines(p,new[]{new Point(2,6),new Point(18,6),new Point(14,2)});
                    g.DrawLines(p,new[]{new Point(18,14),new Point(2,14),new Point(6,18)});
                    break;
                case 4:
                    for (int i=0; i<3; i++)
                    {
                        int x = i == 1 ? 13 : 7, y = 4+i*6;
                        g.DrawLine(p,2,y,x-2,y);
                        g.DrawEllipse(p,x-2,y-2,4,4);
                        g.DrawLine(p,x+2,y,18,y);
                    }
                    break;
            }
        }
    }
}


internal sealed partial class Advanced {
    readonly KeyDeck deck=new KeyDeck(); readonly Panel keyArea=new Panel(); readonly Label selected=Theme.Label("",14,Theme.Ink,true);
    readonly ComboBox assignment=new StudioSelect();readonly TextBox repeats=new TextBox();readonly Button tint=new Button();
    bool syncing;FlowLayoutPanel inspector;Dictionary<string,DataGridViewRow> keyed=new Dictionary<string,DataGridViewRow>();
    string checkpoint;
    string State(){grid.EndEdit();return enabled.Checked+"|"+string.Join("\n",grid.Rows.Cast<DataGridViewRow>().Where(r=>!r.IsNewRow).Select(r=>string.Join("\t",r.Cells.Cast<DataGridViewCell>().Select(c=>Convert.ToString(c.Value)))));}
    public bool CanLeave(){return checkpoint==null||checkpoint==State()||MessageBox.Show(this,"Odrzucić niezapisane zmiany?",Theme.ProductName,MessageBoxButtons.YesNo,MessageBoxIcon.Question)==DialogResult.Yes;}
    public void ShowLighting(KeyDeck source)
    {
        deck.Led = source.Led;
        deck.Brightness = source.Brightness;
        deck.Invalidate();
    }

    public void Embed(int tab,Panel host){
        TopLevel=false;FormBorderStyle=FormBorderStyle.None;MinimumSize=Size.Empty;BackColor=Theme.Bg;ForeColor=Theme.Ink;Dock=DockStyle.Fill;
        host.Controls.Add(this);page.SelectedIndex=tab;page.Visible=false;
        foreach(Control parent in Controls)if(parent is FlowLayoutPanel)foreach(Control c in parent.Controls){if(c is Button){Theme.Button((Button)c,c==save);if(c.Text=="Odczytaj")c.Visible=false;}if(c is ComboBox)Theme.Combo((ComboBox)c);}
        Theme.RoundControl(grid,12);grid.ColumnHeadersBorderStyle=DataGridViewHeaderBorderStyle.None;grid.RowHeadersBorderStyle=DataGridViewHeaderBorderStyle.None;grid.EnableHeadersVisualStyles=false;grid.BorderStyle=BorderStyle.None;grid.GridColor=Theme.Bg;grid.BackgroundColor=Theme.Surface;grid.DefaultCellStyle.BackColor=Theme.Surface;grid.DefaultCellStyle.ForeColor=Theme.Ink;grid.DefaultCellStyle.SelectionBackColor=Color.FromArgb(74,76,100);grid.DefaultCellStyle.SelectionForeColor=Color.White;grid.ColumnHeadersDefaultCellStyle.BackColor=Theme.ControlBg;grid.ColumnHeadersDefaultCellStyle.ForeColor=Theme.Ink;grid.RowHeadersDefaultCellStyle=grid.ColumnHeadersDefaultCellStyle;grid.RowTemplate.Height=32;
        grid.ColumnHeadersHeightSizeMode=DataGridViewColumnHeadersHeightSizeMode.DisableResizing;grid.ColumnHeadersHeight=38;message.ForeColor=Theme.Muted;message.Font=new Font("Segoe UI",9);message.MaximumSize=new Size(570,0);
        if(tab==0||tab==3){
            grid.Visible=false;keyArea.Dock=DockStyle.Fill;Controls.Add(keyArea);keyArea.BringToFront();
            inspector=Theme.Flow();inspector.Dock=DockStyle.Bottom;inspector.BackColor=Theme.Surface;inspector.Padding=new Padding(12,4,6,2);deck.Dock=DockStyle.Fill;deck.BackColor=Theme.Bg;
            Theme.RoundControl(inspector,12);keyArea.Controls.Add(deck);keyArea.Controls.Add(inspector);
            inspector.Controls.Add(Theme.Field("Wybrany klawisz",selected,125));
            if(tab==0){assignment.DropDownStyle=ComboBoxStyle.DropDown;assignment.AutoCompleteMode=AutoCompleteMode.SuggestAppend;assignment.AutoCompleteSource=AutoCompleteSource.ListItems;Theme.Combo(assignment);
                inspector.Controls.Add(Theme.Field("Przypisana funkcja",assignment,235));inspector.Controls.Add(Theme.Field("Powtórzenia makra",repeats,125));
                assignment.SelectedIndexChanged+=delegate{ChangeAction();};assignment.Validated+=delegate{ChangeAction();};repeats.TextChanged+=delegate{var r=Current();if(!syncing&&r!=null)r.Cells[2].Value=repeats.Text;};
            }else{Theme.Button(tint);inspector.Controls.Add(Theme.Field("Kolor klawisza",tint,150));tint.Click+=delegate{var row=Current();if(row==null)return;using(var d=new ColorDialog{FullOpen=true,Color=ParseColor(row.Cells[1].Value)})if(d.ShowDialog()==DialogResult.OK){row.Cells[1].Value=Html(d.Color);UpdateInspector();deck.Invalidate();}};deck.Led=delegate(string id){DataGridViewRow r;return keyed.TryGetValue(id,out r)?(Color?)ParseColor(r.Cells[1].Value):null;};}
            deck.Pick=delegate{UpdateInspector();};slot.SelectedIndexChanged+=delegate{SyncDeck();};
            foreach(Control panel in Controls)if(panel is FlowLayoutPanel)foreach(var b in panel.Controls.OfType<Button>())if(b==save||b.Text=="Odczytaj")b.Click+=delegate{if(save.Enabled)SyncDeck();};
            SyncDeck();
        }else if(tab==2){
            var pairDeck=new KeyDeck{Dock=DockStyle.Top,Height=185,Selected="",BackColor=Theme.Bg};Controls.Add(pairDeck);pairDeck.BringToFront();grid.BringToFront();bool secondKey=false;
            pairDeck.Pick=delegate(string id){if(!keys.ContainsKey(id))return;var row=grid.CurrentRow;if(row==null||row.IsNewRow){int index=grid.Rows.Add();row=grid.Rows[index];row.Cells[2].Value=Modes[0];secondKey=false;}
                int field=secondKey?1:0;grid.CurrentCell=row.Cells[field];row.Cells[field].Value=id;secondKey=!secondKey;grid.EndEdit();};
            grid.CellClick+=delegate(object o,DataGridViewCellEventArgs e){if(e.ColumnIndex==0||e.ColumnIndex==1)secondKey=e.ColumnIndex==1;};
            pairDeck.Led=delegate(string id){var row=grid.CurrentRow;return row!=null&&(Convert.ToString(row.Cells[0].Value)==id||Convert.ToString(row.Cells[1].Value)==id)?(Color?)Color.MediumSeaGreen:null;};
            grid.SelectionChanged+=delegate{pairDeck.Invalidate();};grid.CellValueChanged+=delegate{pairDeck.Invalidate();};
        }Show();checkpoint=State();
    }
    DataGridViewRow Current(){DataGridViewRow r;return keyed.TryGetValue(deck.Selected,out r)?r:null;}
    void SyncDeck(){keyed.Clear();foreach(DataGridViewRow r in grid.Rows)if(r.Tag is int)keyed[Matrix.Names[(int)r.Tag]]=r;
        syncing=true;if(Tab==0){assignment.Items.Clear();if(grid.Columns.Count>1){var col=(DataGridViewComboBoxColumn)grid.Columns[1];assignment.Items.AddRange(col.Items.Cast<object>().ToArray());}}syncing=false;UpdateInspector();if(Tab==0 && save.Enabled)message.Text="";deck.Invalidate();}
    void ChangeAction(){var r=Current();if(syncing||r==null)return;string value=assignment.Text;if(assignment.Items.Contains(value)){r.Cells[1].Value=value;repeats.Parent.Visible=value.StartsWith("Makro ");}else if(!assignment.Focused)assignment.Text=Convert.ToString(r.Cells[1].Value);}
    void UpdateInspector(){var r=Current();syncing=true;selected.Text=KeyDeck.KeyName(deck.Selected);if(r!=null){string val=Convert.ToString(r.Cells[1].Value);if(Tab==0){assignment.Text=val;repeats.Text=Convert.ToString(r.Cells[2].Value);repeats.Parent.Visible=val.StartsWith("Makro ");}else{tint.Text=val;tint.BackColor=ParseColor(val);tint.ForeColor=tint.BackColor.GetBrightness()>.53?Color.Black:Color.White;}}syncing=false;}
}

internal partial class Editor
{
    readonly Panel stage = new Panel();
    readonly KeyDeck mini = new KeyDeck { Width=218, Height=99, Selected="", Enabled=false, BackColor=Theme.Rail };
    readonly Label heading = Theme.Label("",17,Theme.Ink,true);
    readonly Label connection = Theme.Label("",10,Theme.Muted);
    readonly StudioButton[] nav = new StudioButton[5];
    readonly string[] titles = {"Mapa klawiszy","Podświetlenie","Makra","Snap Tap","Ustawienia profilu"};
    Keyboard device;
    Advanced active;
    Lighting lighting;
    int section, loadedProfile = -1;
    bool switching;

    void BuildStudio()
    {
        Text = Theme.ProductName;
        AutoScaleMode = AutoScaleMode.Dpi;
        Font = new Font("Segoe UI",10);
        BackColor = Theme.Bg;
        ForeColor = Theme.Ink;
        StartPosition = FormStartPosition.CenterScreen;
        ClientSize = new Size(1320,800);
        MinimumSize = new Size(990,680);

        var body = new TableLayoutPanel { Dock=DockStyle.Fill, ColumnCount=1, RowCount=3,
            Padding=new Padding(30,18,30,6), Margin=Padding.Empty };
        body.RowStyles.Add(new RowStyle(SizeType.Absolute,42));
        body.RowStyles.Add(new RowStyle(SizeType.Percent,100));
        body.RowStyles.Add(new RowStyle(SizeType.Absolute,36));
        body.Controls.Add(heading,0,0);
        stage.Dock = DockStyle.Fill;
        stage.Margin = Padding.Empty;
        body.Controls.Add(stage,0,1);
        status.ForeColor = Theme.Muted;
        status.Dock = DockStyle.Fill;
        status.Font = new Font("Segoe UI",9);
        status.TextAlign = ContentAlignment.MiddleLeft;
        status.AutoEllipsis = true;
        body.Controls.Add(status,0,2);
        Controls.Add(body);

        var rail = new FlowLayoutPanel { Dock=DockStyle.Right, Width=256, BackColor=Theme.Rail,
            FlowDirection=FlowDirection.TopDown, WrapContents=false, AutoScroll=true,
            Padding=new Padding(18,18,12,10), Margin=Padding.Empty };
        Controls.Add(rail);
        var model = Theme.Label("ALU87B Delta",13,Theme.Ink,true);
        model.Margin = new Padding(3,0,0,1);
        rail.Controls.Add(model);
        rail.Controls.Add(Theme.Label(" ANSI  /  87 klawiszy",9,Theme.Muted));
        mini.Margin = new Padding(0,0,0,12);
        rail.Controls.Add(mini);
        profile.Items.Clear();
        profile.Items.AddRange(new[]{"Profil sprzętowy 1","Profil sprzętowy 2","Profil sprzętowy 3"});
        profile.Width = 214;
        Theme.Combo(profile);
        rail.Controls.Add(profile);
        profile.SelectedIndex = 0;
        var toolsLabel = Theme.Label("Narzędzia",9,Theme.Muted,true);
        toolsLabel.Margin = new Padding(3,19,0,8);
        rail.Controls.Add(toolsLabel);
        foreach (int i in new[]{1,0,2,3,4})
        {
            int index = i;
            var b = new StudioButton { Text=titles[i], Width=218, Symbol=i, BackColor=Theme.Rail, Margin=new Padding(0,0,0,2) };
            b.Click += delegate { Navigate(index); };
            rail.Controls.Add(b);
            nav[i] = b;
        }
        var refresh = new StudioButton { Text="Odśwież urządzenie", Width=218, BackColor=Theme.ControlBg, Margin=new Padding(0,16,0,0) };
        refresh.Click += delegate { Navigate(section); };
        rail.Controls.Add(refresh);

        var mast = new Panel { Dock=DockStyle.Top, Height=55, BackColor=Theme.Rail };
        mast.Paint += delegate(object sender, PaintEventArgs e)
        {
            Graphics g = e.Graphics;
            g.SmoothingMode = SmoothingMode.AntiAlias;
            using (var p = new Pen(Theme.Lilac,2.4f))
            {
                p.LineJoin = LineJoin.Round;
                g.DrawLines(p,new[]{new Point(30,37),new Point(42,16),new Point(54,37),new Point(39,37),new Point(43,30)});
            }
        };
        var logo = Theme.Label(Theme.ProductName,13,Theme.Ink,true);
        logo.Location = new Point(64,14);
        mast.Controls.Add(logo);
        connection.AutoSize = false;
        connection.Dock = DockStyle.Right;
        connection.Width = rail.Width-20;
        connection.TextAlign = ContentAlignment.MiddleLeft;
        mast.Controls.Add(connection);
        Controls.Add(mast);

        profile.SelectedIndexChanged += delegate { Navigate(section); };
        save.Text = "Zapisz ustawienia";
        activate.Text = "Aktywuj profil";
        Theme.Button(save,true);
        Theme.Button(activate);
        Theme.Button(color);
        multi.Text = "Wielokolorowy";
        foreach (var c in new[]{effect,bright,speed,poll,debounce}) Theme.Combo(c);
        effect.SelectedIndexChanged += delegate { if (snapshot != null) ShowEffect(); };
        color.Click += delegate
        {
            using (var d = new ColorDialog { Color=color.BackColor, FullOpen=true })
                if (d.ShowDialog()==DialogResult.OK) SetColor(d.Color);
        };
        save.Click += delegate { Run(delegate { Save(); ShowPreview(snapshot); }); };
        activate.Click += delegate
        {
            Run(delegate { device.Activate(Profile); status.Text="Wysłano polecenie aktywacji profilu "+Profile+"."; });
        };
        FormClosing += delegate(object sender,FormClosingEventArgs e) { e.Cancel = !CanSwitch(); };
        FormClosed += delegate { if (device != null) device.Dispose(); };
        Shown += delegate
        {
            switching = true;
            try { using (Keyboard kb=Keyboard.Open()) profile.SelectedIndex=kb.ActiveProfile()-1; }
            catch (Exception ex) { status.Text=ex.Message; }
            finally { switching=false; }
            Navigate(1);
        };
    }

    bool CanSwitch()
    {
        return (lighting == null || lighting.CanLeave()) && (active == null || active.CanLeave());
    }

    void ResetStage()
    {
        mini.Led = null;
        mini.Invalidate();
        lighting = null;
        if (active != null) { active.Dispose(); active=null; }
        if (device != null) { device.Dispose(); device=null; }
        foreach (Control c in new Control[]{effect,bright,speed,poll,debounce,color,multi,save,activate})
            if (c.Parent!=null) c.Parent.Controls.Remove(c);
        foreach (Control c in stage.Controls.Cast<Control>().ToArray()) c.Dispose();
        snapshot=null;
    }

    void ShowPreview(byte[] data)
    {
        if (data == null) return;
        mini.Brightness = data[10+data[9]];
        Color single = Color.FromArgb(data[59],data[67],data[75]);
        mini.Led = delegate { return single; };
        if (data[9] == 14 && data[53] >= 1 && data[53] <= 5)
        {
            try
            {
                byte[] rg = device.Block(10,Profile,data[53],1);
                byte[] blue = device.Block(10,Profile,data[53],2);
                mini.Led = delegate(string id)
                {
                    int i = Array.IndexOf(Matrix.Names,id);
                    if (i < 0) return null;
                    return Color.FromArgb(rg[8+i],rg[104+i],blue[8+i]);
                };
            }
            catch (System.IO.IOException) { mini.Led=null; }
            catch (System.ComponentModel.Win32Exception) { mini.Led=null; }
        }
        mini.Invalidate();
        if (active != null && section == 0) active.ShowLighting(mini);
    }

    void Navigate(int n)
    {
        if (switching) return;
        if (!CanSwitch())
        {
            switching=true;
            profile.SelectedIndex=loadedProfile;
            switching=false;
            return;
        }
        loadedProfile=profile.SelectedIndex;
        section=n;
        ResetStage();
        heading.Text=titles[n];
        for (int i=0; i<nav.Length; i++)
        {
            nav[i].Active=i==n;
            nav[i].Invalidate();
        }
        try
        {
            device=Keyboard.Open();
            byte[] data=device.Read(Profile);
            connection.Text="●   Połączono przez USB";
            connection.ForeColor=Color.FromArgb(134,219,187);
            status.Text="";
            if (n==1)
            {
                lighting=new Lighting(device,Profile,delegate(string text){status.Text=text;},mini);
                stage.Controls.Add(lighting);
            }
            else
            {
                if (n<4)
                {
                    active=new Advanced(device,Profile);
                    active.Embed(new[]{0,3,1,2}[n],stage);
                }
                else
                {
                    Settings();
                    LoadData(data);
                }
                ShowPreview(data);
            }
        }
        catch (Exception ex)
        {
            ResetStage();
            connection.Text="○   Rozłączono";
            connection.ForeColor=Theme.Muted;
            status.Text=ex.Message;
            stage.Controls.Add(new KeyDeck { Dock=DockStyle.Fill, Enabled=false, BackColor=Theme.Bg, Selected="" });
        }
    }

    void Settings()
    {
        var wrap = new FlowLayoutPanel { Dock=DockStyle.Fill, AutoScroll=true, BackColor=Theme.Surface,
            Padding=new Padding(22), FlowDirection=FlowDirection.TopDown, WrapContents=false };
        Theme.RoundControl(wrap,14);
        wrap.Paint+=delegate(object sender, PaintEventArgs e)
        {
            e.Graphics.SmoothingMode=SmoothingMode.AntiAlias;
            e.Graphics.Clear(Theme.Bg);
            using (var path=Theme.Rounded(wrap.ClientRectangle,14))
            using (var brush=new SolidBrush(Theme.Surface)) e.Graphics.FillPath(brush,path);
        };
        stage.Controls.Add(wrap);
        wrap.Controls.Add(Theme.Label("Podświetlenie",14,Theme.Ink,true));
        var line = Theme.Flow();
        line.Controls.Add(Theme.Field("Efekt",effect,175));
        line.Controls.Add(Theme.Field("Jasność",bright,100));
        line.Controls.Add(Theme.Field("Prędkość",speed,100));
        wrap.Controls.Add(line);
        var rgb = Theme.Flow();
        rgb.Controls.Add(Theme.Field("Kolor",color,140));
        multi.Width=160;
        multi.Margin=new Padding(12,30,0,0);
        rgb.Controls.Add(multi);
        wrap.Controls.Add(rgb);
        var perf=Theme.Flow();
        perf.Controls.Add(Theme.Field("Raportowanie",poll,145));
        perf.Controls.Add(Theme.Field("Debounce",debounce,105));
        wrap.Controls.Add(perf);
        var buttons=Theme.Flow();
        buttons.Controls.Add(save);
        buttons.Controls.Add(activate);
        wrap.Controls.Add(buttons);
        var files=Theme.Flow();
        foreach (bool mode in new[]{true,false})
        {
            bool export=mode;
            Button b=new Button { Text=export?"Eksportuj profil":"Importuj profil" };
            Theme.Button(b);
            b.Click+=delegate { Run(delegate { ProfileFile.Choose(device,Profile,export); Read(); ShowPreview(snapshot); }); };
            files.Controls.Add(b);
        }
        wrap.Controls.Add(files);
    }
}
