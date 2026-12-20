package com.filou.projectnull;

import android.app.Notification;
import android.app.NotificationChannel;
import android.app.NotificationManager;
import android.content.Context;
import android.content.SharedPreferences;
import android.os.Build;

import androidx.annotation.NonNull;
import androidx.work.Worker;
import androidx.work.WorkerParameters;

import org.json.JSONObject;

import java.io.BufferedReader;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;

public final class NtfyPollWorker extends Worker {
    private static final String PREFS = "project_null_settings";
    private static final String CHANNEL = "project_null_messages";

    public NtfyPollWorker(@NonNull Context context, @NonNull WorkerParameters params) {
        super(context, params);
    }

    @NonNull
    @Override
    public Result doWork() {
        String topic = getInputData().getString("topic");
        if (topic == null || !topic.matches("[A-Za-z0-9_-]{1,64}")) {
            return Result.failure();
        }

        SharedPreferences prefs = getApplicationContext()
                .getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        String previousTopic = prefs.getString("ntfy_last_topic", "");
        if (!topic.equals(previousTopic)) {
            prefs.edit()
                    .putString("ntfy_last_topic", topic)
                    .remove("ntfy_last_id")
                    .putBoolean("ntfy_initialized", false)
                    .apply();
        }
        String lastId = topic.equals(previousTopic)
                ? prefs.getString("ntfy_last_id", "") : "";
        boolean initialized = topic.equals(previousTopic)
                && prefs.getBoolean("ntfy_initialized", false);

        HttpURLConnection connection = null;
        try {
            String address = "https://ntfy.sh/" + topic + "/json?poll=1";
            if (lastId.isEmpty()) {
                address += "&since=latest";
            } else {
                address += "&since=" + lastId;
            }

            connection = (HttpURLConnection) new URL(address).openConnection();
            connection.setRequestMethod("GET");
            connection.setConnectTimeout(10000);
            connection.setReadTimeout(12000);
            connection.setRequestProperty("Accept", "application/x-ndjson");
            int code = connection.getResponseCode();
            if (code < 200 || code >= 300) {
                return Result.retry();
            }

            String newestId = lastId;
            try (InputStream stream = connection.getInputStream();
                 BufferedReader reader = new BufferedReader(
                         new InputStreamReader(stream, StandardCharsets.UTF_8))) {
                String line;
                while ((line = reader.readLine()) != null) {
                    if (line.trim().isEmpty()) continue;
                    JSONObject event = new JSONObject(line);
                    if (!"message".equals(event.optString("event"))) continue;

                    String id = event.optString("id", "");
                    String title = event.optString("title", "PROJECT: NULL");
                    String message = event.optString("message", "Nouvel événement reçu.");
                    if (!id.isEmpty()) newestId = id;

                    if (initialized) {
                        showNotification(title, message, id);
                    }
                }
            }

            SharedPreferences.Editor edit = prefs.edit()
                    .putBoolean("ntfy_initialized", true);
            if (!newestId.isEmpty()) edit.putString("ntfy_last_id", newestId);
            edit.apply();
            return Result.success();
        } catch (Exception exception) {
            return Result.retry();
        } finally {
            if (connection != null) connection.disconnect();
        }
    }

    private void showNotification(String title, String message, String id) {
        Context context = getApplicationContext();
        NotificationManager manager = (NotificationManager)
                context.getSystemService(Context.NOTIFICATION_SERVICE);
        if (manager == null) return;

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationChannel channel = new NotificationChannel(
                    CHANNEL, "PROJECT: NULL", NotificationManager.IMPORTANCE_DEFAULT);
            channel.setDescription("Notifications envoyées par ton mod PROJECT: NULL.");
            manager.createNotificationChannel(channel);
        }

        Notification.Builder builder = Build.VERSION.SDK_INT >= Build.VERSION_CODES.O
                ? new Notification.Builder(context, CHANNEL)
                : new Notification.Builder(context);
        builder.setSmallIcon(android.R.drawable.ic_dialog_info)
                .setContentTitle(title)
                .setContentText(message)
                .setStyle(new Notification.BigTextStyle().bigText(message))
                .setAutoCancel(true);
        int notificationId = id.isEmpty() ? (title + message).hashCode() : id.hashCode();
        manager.notify(notificationId, builder.build());
    }
}
