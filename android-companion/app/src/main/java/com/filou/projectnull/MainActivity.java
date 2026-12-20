package com.filou.projectnull;

import android.Manifest;
import android.app.Activity;
import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageManager;
import android.graphics.Typeface;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.CompoundButton;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.Switch;
import android.widget.TextView;

import androidx.work.Constraints;
import androidx.work.ExistingPeriodicWorkPolicy;
import androidx.work.NetworkType;
import androidx.work.PeriodicWorkRequest;
import androidx.work.WorkManager;
import androidx.work.Data;

import java.util.concurrent.TimeUnit;

public final class MainActivity extends Activity {
    private static final String PREFS = "project_null_settings";
    private static final String TOPIC_KEY = "ntfy_topic";
    private static final String WORK_NAME = "project_null_ntfy_poll";
    private static final int REQUEST_NOTIFICATIONS = 44;

    private EditText topicInput;
    private TextView status;
    private Switch notificationsSwitch;
    private SharedPreferences prefs;

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        prefs = getSharedPreferences(PREFS, MODE_PRIVATE);

        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setPadding(dp(24), dp(28), dp(24), dp(24));
        page.setBackgroundColor(0xFF101214);

        TextView title = new TextView(this);
        title.setText("PROJECT: NULL");
        title.setTextColor(0xFFF2F0E8);
        title.setTextSize(27);
        title.setTypeface(Typeface.DEFAULT, Typeface.BOLD);
        page.addView(title);

        TextView subtitle = new TextView(this);
        subtitle.setText("COMPANION • ANDROID");
        subtitle.setTextColor(0xFFB7B09B);
        subtitle.setTextSize(12);
        subtitle.setPadding(0, dp(4), 0, dp(22));
        page.addView(subtitle);

        TextView explanation = new TextView(this);
        explanation.setText("Cette application reçoit les événements envoyés volontairement par ton mod. Elle ne parcourt pas tes fichiers et ne contrôle pas ton téléphone.");
        explanation.setTextColor(0xFFE0DED6);
        explanation.setTextSize(15);
        page.addView(explanation);

        TextView label = new TextView(this);
        label.setText("Sujet ntfy personnel");
        label.setTextColor(0xFFF2F0E8);
        label.setTextSize(14);
        label.setPadding(0, dp(24), 0, dp(8));
        page.addView(label);

        topicInput = new EditText(this);
        topicInput.setSingleLine(true);
        topicInput.setHint("https://ntfy.sh/mon-sujet");
        topicInput.setTextColor(0xFFFFFFFF);
        topicInput.setHintTextColor(0xFF888888);
        topicInput.setText(prefs.getString(TOPIC_KEY, ""));
        page.addView(topicInput);

        Button save = button("Enregistrer le sujet");
        page.addView(save);
        save.setOnClickListener(v -> saveTopic());

        notificationsSwitch = new Switch(this);
        notificationsSwitch.setText("Recevoir les notifications");
        notificationsSwitch.setTextColor(0xFFF2F0E8);
        notificationsSwitch.setPadding(0, dp(20), 0, dp(12));
        notificationsSwitch.setChecked(prefs.getBoolean("notifications_enabled", false));
        page.addView(notificationsSwitch);

        notificationsSwitch.setOnCheckedChangeListener((button, checked) -> {
            if (checked) {
                String topic = extractTopic(topicInput.getText().toString().trim());
                if (topic == null) {
                    notificationsSwitch.setChecked(false);
                    showStatus("Adresse refusée : utilise https://ntfy.sh/ suivi d'un sujet simple.");
                    return;
                }
                prefs.edit().putString(TOPIC_KEY, "https://ntfy.sh/" + topic).apply();
                if (Build.VERSION.SDK_INT >= 33
                        && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS)
                        != PackageManager.PERMISSION_GRANTED) {
                    requestPermissions(new String[]{Manifest.permission.POST_NOTIFICATIONS},
                            REQUEST_NOTIFICATIONS);
                } else {
                    enableNotifications(topic);
                }
            } else {
                prefs.edit().putBoolean("notifications_enabled", false).apply();
                WorkManager.getInstance(this).cancelUniqueWork(WORK_NAME);
                showStatus("Notifications désactivées.");
            }
        });

        Button open = button("Ouvrir le sujet ntfy");
        page.addView(open);
        open.setOnClickListener(v -> {
            String topic = extractTopic(topicInput.getText().toString().trim());
            if (topic == null) {
                showStatus("Saisis une adresse ntfy.sh valide.");
                return;
            }
            Intent intent = new Intent(Intent.ACTION_VIEW,
                    Uri.parse("https://ntfy.sh/" + topic));
            startActivity(intent);
        });

        status = new TextView(this);
        status.setTextColor(0xFFB7D7C2);
        status.setTextSize(13);
        status.setPadding(0, dp(18), 0, dp(12));
        page.addView(status);

        TextView note = new TextView(this);
        note.setText("La réception utilise une vérification périodique Android (environ toutes les 15 minutes au minimum, parfois plus tard selon les économies de batterie). Ce n'est pas une alerte instantanée. Active-la uniquement si tu souhaites recevoir ces messages.");
        note.setTextColor(0xFFAAA9A3);
        note.setTextSize(12);
        note.setPadding(0, dp(18), 0, 0);
        page.addView(note);

        ScrollView scroll = new ScrollView(this);
        scroll.addView(page);
        setContentView(scroll);
    }

    private void saveTopic() {
        String topic = extractTopic(topicInput.getText().toString().trim());
        if (topic == null) {
            showStatus("Adresse refusée : utilise https://ntfy.sh/ suivi d'un sujet simple.");
            return;
        }
        prefs.edit().putString(TOPIC_KEY, "https://ntfy.sh/" + topic).apply();
        showStatus("Sujet enregistré sur cet appareil.");
        if (notificationsSwitch.isChecked()) enableNotifications(topic);
    }

    private String extractTopic(String value) {
        try {
            Uri uri = Uri.parse(value);
            String path = uri.getPath();
            if (!"https".equals(uri.getScheme()) || !"ntfy.sh".equals(uri.getHost())
                    || uri.getUserInfo() != null || uri.getQuery() != null
                    || uri.getFragment() != null || path == null
                    || !path.matches("/[A-Za-z0-9_-]{1,64}/?")) {
                return null;
            }
            return path.replace("/", "");
        } catch (RuntimeException ignored) {
            return null;
        }
    }

    private void enableNotifications(String topic) {
        Data input = new Data.Builder().putString("topic", topic).build();
        Constraints constraints = new Constraints.Builder()
                .setRequiredNetworkType(NetworkType.CONNECTED)
                .build();
        PeriodicWorkRequest request = new PeriodicWorkRequest.Builder(
                NtfyPollWorker.class, 15, TimeUnit.MINUTES)
                .setInputData(input)
                .setConstraints(constraints)
                .build();
        WorkManager.getInstance(this).enqueueUniquePeriodicWork(
                WORK_NAME, ExistingPeriodicWorkPolicy.UPDATE, request);
        prefs.edit().putBoolean("notifications_enabled", true).apply();
        showStatus("Réception activée. Android vérifiera les nouveaux messages périodiquement.");
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, String[] permissions, int[] results) {
        super.onRequestPermissionsResult(requestCode, permissions, results);
        if (requestCode == REQUEST_NOTIFICATIONS) {
            if (results.length > 0 && results[0] == PackageManager.PERMISSION_GRANTED) {
                String topic = extractTopic(topicInput.getText().toString().trim());
                if (topic != null) enableNotifications(topic);
            } else {
                notificationsSwitch.setChecked(false);
                showStatus("Permission de notifications refusée : la réception reste désactivée.");
            }
        }
    }

    private Button button(String text) {
        Button button = new Button(this);
        button.setText(text);
        button.setAllCaps(false);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT);
        params.topMargin = dp(12);
        button.setLayoutParams(params);
        return button;
    }

    private void showStatus(String message) {
        status.setText(message);
    }

    private int dp(int value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }
}
