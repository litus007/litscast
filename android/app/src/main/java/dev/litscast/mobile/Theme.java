package dev.litscast.mobile;

import android.content.Context;
import android.graphics.Typeface;
import android.graphics.drawable.Drawable;
import android.graphics.drawable.GradientDrawable;
import android.graphics.drawable.StateListDrawable;
import android.util.TypedValue;
import android.view.View;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;

/**
 * Litscast on the phone: a dark stage (like a camera app, so the preview
 * carries the picture) with colour that means something — amber is the
 * brand and the main action, green is on air, red stops or records, blue
 * is "connecting / information". Professional, not grey: surfaces are a
 * deep blue-charcoal, corners are soft and every touch target is at
 * least 48dp.
 */
final class Theme {
    static final int STAGE = 0xFF0B0D10;
    static final int INSET = 0xFF0E1116;
    static final int PANEL = 0xFF12151A;
    static final int HEADER = 0xFF161A20;
    static final int CHROME = 0xFF1A1F27;
    static final int CARD = 0xFF181D24;
    static final int LINE = 0xFF2A323E;
    static final int CONTROL = 0xFF232A34;
    static final int CONTROL_HOVER = 0xFF2C3541;
    static final int CONTROL_PRESS = 0xFF36404D;
    static final int SELECTED = 0xFF2E2716;
    static final int ACCENT = 0xFFF2C14E;
    static final int ACCENT_PRESS = 0xFFD9A52E;
    static final int ACCENT_SOFT = 0x29F2C14E;
    static final int ON_ACCENT = 0xFF1A1408;
    static final int INK = 0xFFF7F5EF;
    static final int DIM = 0xFFC7CDD6;
    static final int DIM2 = 0xFF9AA3B2;
    static final int DANGER = 0xFFFF5A4E;
    static final int DANGER_PRESS = 0xFFE33F36;
    static final int DANGER_SOFT = 0x29FF5A4E;
    static final int ONAIR = 0xFF3DCB63;
    static final int ONAIR_SOFT = 0x293DCB63;
    static final int INFO = 0xFF4CC3FF;
    static final int INFO_SOFT = 0x294CC3FF;

    static final int RADIUS_BUTTON = 12;
    static final int RADIUS_CARD = 16;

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
        if (stroke != 0) {
            d.setStroke(Math.max(1, dp(c, 1)), stroke);
        }
        return d;
    }

    /** Card surface used to group one idea (destí, qualitat, connexió…). */
    static GradientDrawable card(Context c) {
        return bordered(c, CARD, LINE, RADIUS_CARD);
    }

    static StateListDrawable states(Drawable normal, Drawable pressed) {
        StateListDrawable s = new StateListDrawable();
        s.addState(new int[]{android.R.attr.state_pressed}, pressed);
        s.addState(new int[]{android.R.attr.state_focused}, pressed);
        s.addState(new int[]{}, normal);
        return s;
    }

    static void styleButton(Button b, int normalFill, int pressedFill, int stroke, int textColor) {
        Context c = b.getContext();
        b.setAllCaps(false);
        b.setTextColor(textColor);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f);
        b.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        StateListDrawable s = new StateListDrawable();
        s.addState(new int[]{-android.R.attr.state_enabled},
                bordered(c, CONTROL, LINE, RADIUS_BUTTON));
        s.addState(new int[]{android.R.attr.state_pressed},
                bordered(c, pressedFill, stroke, RADIUS_BUTTON));
        // Keyboard / switch-access focus must be visible, not just pressed.
        s.addState(new int[]{android.R.attr.state_focused},
                bordered(c, pressedFill, ACCENT, RADIUS_BUTTON));
        s.addState(new int[]{}, bordered(c, normalFill, stroke, RADIUS_BUTTON));
        b.setBackground(s);
        b.setMinHeight(dp(c, 48));
        b.setMinimumHeight(dp(c, 48));
        b.setPadding(dp(c, 14), dp(c, 10), dp(c, 14), dp(c, 10));
        b.setStateListAnimator(null);
    }

    static Button secondary(Context c, String text) {
        Button b = new Button(c);
        styleButton(b, CONTROL, CONTROL_PRESS, LINE, INK);
        b.setText(text);
        return b;
    }

    /** The one main action on a screen: taller, amber, bold. */
    static Button primary(Context c, String text) {
        Button b = new Button(c);
        styleButton(b, ACCENT, ACCENT_PRESS, 0, ON_ACCENT);
        b.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 16f);
        b.setMinHeight(dp(c, 56));
        b.setMinimumHeight(dp(c, 56));
        b.setText(text);
        return b;
    }

    static Button danger(Context c, String text) {
        Button b = new Button(c);
        styleButton(b, DANGER, DANGER_PRESS, 0, 0xFFFFFFFF);
        b.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
        b.setText(text);
        return b;
    }

    static Button quiet(Context c, String text) {
        Button b = new Button(c);
        styleButton(b, 0x00000000, CONTROL_HOVER, 0, DIM);
        b.setText(text);
        return b;
    }

    /** Selected look for toggle-like buttons (tabs, profiles, scenes). */
    static void markSelected(Button b, boolean selected) {
        if (selected) {
            styleButton(b, SELECTED, CONTROL_PRESS, ACCENT, ACCENT);
        } else {
            styleButton(b, CONTROL, CONTROL_PRESS, LINE, INK);
        }
        b.setSelected(selected);
    }

    static EditText field(Context c, String hint) {
        EditText e = new EditText(c);
        e.setHint(hint);
        e.setTextColor(INK);
        e.setHintTextColor(DIM2);
        e.setTextSize(TypedValue.COMPLEX_UNIT_SP, 14f);
        e.setSingleLine(true);
        e.setMinHeight(dp(c, 52));
        StateListDrawable s = new StateListDrawable();
        s.addState(new int[]{android.R.attr.state_focused},
                bordered(c, INSET, ACCENT, RADIUS_BUTTON));
        s.addState(new int[]{}, bordered(c, INSET, LINE, RADIUS_BUTTON));
        e.setBackground(s);
        e.setPadding(dp(c, 12), dp(c, 10), dp(c, 12), dp(c, 10));
        return e;
    }

    static TextView label(Context c, String text) {
        TextView t = new TextView(c);
        t.setText(text);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12.5f);
        t.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        t.setTextColor(DIM);
        t.setPadding(0, dp(c, 10), 0, dp(c, 5));
        return t;
    }

    static TextView helper(Context c, String text) {
        TextView t = new TextView(c);
        t.setText(text);
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f);
        t.setTextColor(DIM2);
        t.setLineSpacing(0, 1.2f);
        t.setPadding(0, dp(c, 6), 0, 0);
        return t;
    }

    static TextView section(Context c, String text) {
        TextView t = new TextView(c);
        t.setText(text.toUpperCase());
        t.setTextSize(TypedValue.COMPLEX_UNIT_SP, 11.5f);
        t.setLetterSpacing(0.09f);
        t.setTypeface(Typeface.create("sans-serif-medium", Typeface.BOLD));
        t.setTextColor(ACCENT);
        t.setPadding(0, dp(c, 20), 0, dp(c, 8));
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
