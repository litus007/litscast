package dev.litscast.mobile;

import android.content.Context;
import android.content.res.ColorStateList;
import android.graphics.Typeface;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.RippleDrawable;
import android.graphics.drawable.StateListDrawable;
import android.os.Build;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.View;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * The Console look of the desktop app: neutral dark surfaces, warm text,
 * amber for the active/primary control, green for on air and red for
 * recording or danger. Values follow crates/litscast-rune/src/kit.rs.
 */
final class Theme {
    static final int STAGE = 0xFF080808;
    static final int INSET = 0xFF0B0B0B;
    static final int PANEL = 0xFF141414;
    static final int HEADER = 0xFF1A1A1A;
    static final int CHROME = 0xFF1E1E1E;
    static final int LINE = 0xFF242424;
    static final int CONTROL = 0xFF2A2A2A;
    static final int CONTROL_HOVER = 0xFF343434;
    static final int CONTROL_PRESS = 0xFF3E3E3E;
    static final int SELECTED = 0xFF28251B;
    static final int ACCENT = 0xFFF2C14E;
    static final int ACCENT_HOVER = 0xFFF3C552;
    static final int ACCENT_PRESS = 0xFFD9A52E;
    static final int ACCENT_SOFT = 0x29F2C14E;
    static final int ON_ACCENT = 0xFF1A1408;
    static final int INK = 0xFFF5F5F5;
    static final int DIM = 0xFFBBBBBB;
    static final int DIM2 = 0xFF8F8F8F;
    static final int DANGER = 0xFFFF4D43;
    static final int DANGER_PRESS = 0xFFE33F36;
    static final int ONAIR = 0xFF3DCB63;
    static final int ONAIR_SOFT = 0x293DCB63;

    private Theme() {
    }

    static int dp(Context context, int value) {
        return Math.round(value * context.getResources().getDisplayMetrics().density);
    }

    static GradientDrawable shape(int fill, int stroke, int radiusPx) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(fill);
        d.setCornerRadius(radiusPx);
        if (stroke != 0) {
            d.setStroke(1, stroke);
        }
        return d;
    }

    /** A rounded surface with a 1px hairline border. */
    static GradientDrawable bordered(Context c, int fill, int stroke, int radiusDp) {
        GradientDrawable d = new GradientDrawable();
        d.setColor(fill);
        d.setCornerRadius(dp(c, radiusDp));
        d.setStroke(1, stroke);
        return d;
    }

    static StateListDrawable states(Drawable normal, Drawable pressed) {
        StateListDrawable s = new StateListDrawable();
        s.addState(new int[]{android.R.attr.state_pressed}, pressed);
        s.addState(new int[]{android.R.attr.state_focused}, pressed);
        s.addState(new int[]{}, normal);
        return s;
    }

    static void styleButton(Button b, int normalFill, int pressedFill, int stroke, int textColor) {
        b.setAllCaps(false);
        b.setTextColor(textColor);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        b.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        b.setBackground(states(
                bordered(b.getContext(), normalFill, stroke, 2),
                bordered(b.getContext(), pressedFill, stroke, 2)));
        b.setMinHeight(0);
        b.setMinimumHeight(0);
        b.setPadding(dp(b.getContext(), 12), dp(b.getContext(), 9),
                dp(b.getContext(), 12), dp(b.getContext(), 9));
        b.setStateListAnimator(null);
    }

    static Button secondary(Context c, String text) {
        Button b = new Button(c);
        styleButton(b, CONTROL, CONTROL_HOVER, 0xFF3A3A3A, INK);
        b.setText(text);
        return b;
    }

    static Button primary(Context c, String text) {
        Button b = new Button(c);
        styleButton(b, ACCENT, ACCENT_PRESS, 0, ON_ACCENT);
        b.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
        b.setText(text);
        return b;
    }

    static Button danger(Context c, String text) {
        Button b = new Button(c);
        styleButton(b, DANGER, DANGER_PRESS, 0, 0xFFFFFFFF);
        b.setText(text);
        return b;
    }

    static Button quiet(Context c, String text) {
        Button b = new Button(c);
        styleButton(b, 0x00000000, CONTROL_HOVER, 0, DIM);
        b.setText(text);
        return b;
    }

    static EditText field(Context c, String hint) {
        EditText e = new EditText(c);
        e.setHint(hint);
        e.setTextColor(INK);
        e.setHintTextColor(DIM2);
        e.setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f);
        e.setSingleLine(true);
        StateListDrawable s = new StateListDrawable();
        s.addState(new int[]{android.R.attr.state_focused},
                bordered(c, INSET, ACCENT, 2));
        s.addState(new int[]{}, bordered(c, INSET, 0xFF303030, 2));
        e.setBackground(s);
        e.setPadding(dp(c, 10), dp(c, 9), dp(c, 10), dp(c, 9));
        return e;
    }

    static TextView label(Context c, String text) {
        TextView t = new TextView(c);
        t.setText(text);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f);
        t.setTextColor(DIM);
        t.setPadding(0, dp(c, 10), 0, dp(c, 4));
        return t;
    }

    static TextView section(Context c, String text) {
        TextView t = new TextView(c);
        t.setText(text.toUpperCase());
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11f);
        t.setLetterSpacing(0.08f);
        t.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
        t.setTextColor(DIM2);
        t.setPadding(0, dp(c, 18), 0, dp(c, 8));
        return t;
    }

    static View hairline(Context c) {
        View v = new View(c);
        v.setBackgroundColor(LINE);
        v.setLayoutParams(new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, 1));
        return v;
    }

    static LinearLayout.LayoutParams matchWrap() {
        return new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT);
    }
}
