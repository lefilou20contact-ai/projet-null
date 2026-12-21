package com.filou.projectnull;

import android.app.Activity;
import android.content.SharedPreferences;
import android.graphics.Typeface;
import android.os.Bundle;
import android.view.View;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.ScrollView;
import android.widget.TextView;

import okhttp3.OkHttpClient;
import okhttp3.Request;
import okhttp3.Response;
import okhttp3.WebSocket;
import okhttp3.WebSocketListener;
import okio.ByteString;

import org.json.JSONObject;

import java.util.UUID;
import java.util.concurrent.TimeUnit;

public final class MainActivity extends Activity {
    private static final String PREFS = "project_null_settings";
    private static final String ENDPOINT_KEY = "companion_endpoint";
    private final OkHttpClient client = new OkHttpClient.Builder()
            .readTimeout(0, TimeUnit.MILLISECONDS)
            .build();

    private EditText endpointInput;
    private EditText codeInput;
    private TextView status;
    private TextView connection;
    private TextView lastEvent;
    private Button connectButton;
    private Button ackButton;
    private Button disconnectButton;
    private WebSocket socket;
    private String lastMessageId;

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        SharedPreferences prefs = getSharedPreferences(PREFS, MODE_PRIVATE);
        LinearLayout page = new LinearLayout(this);
        page.setOrientation(LinearLayout.VERTICAL);
        page.setPadding(dp(24), dp(28), dp(24), dp(24));
        page.setBackgroundColor(0xFF101214);

        TextView title = text("PROJECT: NULL", 27, 0xFFF2F0E8, true);
        page.addView(title);
        TextView subtitle = text("COMPANION • ANDROID NODE", 12, 0xFFB7B09B, false);
        subtitle.setPadding(0, dp(4), 0, dp(22));
        page.addView(subtitle);
        page.addView(text("Connexion locale au compagnon desktop. L'application ne lit aucun fichier et ne contrôle pas le téléphone.", 15, 0xFFE0DED6, false));

        page.addView(label("Adresse WebSocket du compagnon"));
        endpointInput = field("ws://192.168.1.10:8765");
        endpointInput.setText(prefs.getString(ENDPOINT_KEY, ""));
        page.addView(endpointInput);

        page.addView(label("Code de jumelage (6 à 8 chiffres)"));
        codeInput = field("000000");
        codeInput.setInputType(2);
        page.addView(codeInput);

        connectButton = button("CONNECTER");
        page.addView(connectButton);
        connectButton.setOnClickListener(v -> connect());

        connection = text("HORS LIGNE", 14, 0xFFE5C45A, true);
        connection.setPadding(0, dp(20), 0, dp(6));
        page.addView(connection);
        lastEvent = text("Aucun événement reçu.", 14, 0xFFE0DED6, false);
        page.addView(lastEvent);

        ackButton = button("ACCUSER RÉCEPTION");
        ackButton.setEnabled(false);
        page.addView(ackButton);
        ackButton.setOnClickListener(v -> send("ack", new JSONObject()));

        disconnectButton = button("COUPER LA CONNEXION");
        disconnectButton.setEnabled(false);
        page.addView(disconnectButton);
        disconnectButton.setOnClickListener(v -> disconnect());

        status = text("En attente du compagnon desktop.", 13, 0xFFB7D7C2, false);
        status.setPadding(0, dp(18), 0, 0);
        page.addView(status);

        TextView note = text("Le serveur desktop doit être démarré sur le même réseau. Le transport ws:// local n'est pas chiffré : utilise-le uniquement sur un réseau de confiance. La connexion réelle dépend encore de l'intégration du serveur PROJECT: NULL.", 12, 0xFFAAA9A3, false);
        note.setPadding(0, dp(22), 0, 0);
        page.addView(note);

        ScrollView scroll = new ScrollView(this);
        scroll.addView(page);
        setContentView(scroll);
    }

    private void connect() {
        String endpoint = endpointInput.getText().toString().trim();
        String code = codeInput.getText().toString().trim();
        if (!(endpoint.startsWith("ws://") || endpoint.startsWith("wss://")) || endpoint.length() > 200) {
            status.setText("Adresse invalide : utilise ws:// ou wss://.");
            return;
        }
        if (!code.matches("[0-9]{6,8}")) {
            status.setText("Le code doit contenir 6 à 8 chiffres.");
            return;
        }
        disconnect();
        getSharedPreferences(PREFS, MODE_PRIVATE).edit().putString(ENDPOINT_KEY, endpoint).apply();
        status.setText("Connexion au serveur…");
        Request request = new Request.Builder().url(endpoint).build();
        socket = client.newWebSocket(request, new WebSocketListener() {
            @Override public void onOpen(WebSocket webSocket, Response response) {
                JSONObject payload = new JSONObject();
                try { payload.put("code", code); payload.put("device_name", android.os.Build.MODEL); }
                catch (Exception ignored) {}
                sendOn(webSocket, "hello", payload);
                runOnUiThread(() -> {
                    connection.setText("CANAL OUVERT — JUMELAGE EN COURS");
                    disconnectButton.setEnabled(true);
                    status.setText("Code envoyé. En attente de validation du compagnon.");
                });
            }
            @Override public void onMessage(WebSocket webSocket, String text) {
                handleMessage(text);
            }
            @Override public void onMessage(WebSocket webSocket, ByteString bytes) {
                handleMessage(bytes.utf8());
            }
            @Override public void onFailure(WebSocket webSocket, Throwable error, Response response) {
                runOnUiThread(() -> {
                    connection.setText("HORS LIGNE");
                    status.setText("Échec de connexion : " + error.getMessage());
                    setDisconnected();
                });
            }
            @Override public void onClosed(WebSocket webSocket, int code, String reason) {
                runOnUiThread(() -> { connection.setText("HORS LIGNE"); status.setText("Connexion fermée."); setDisconnected(); });
            }
        });
    }

    private void handleMessage(String raw) {
        try {
            JSONObject message = new JSONObject(raw);
            if (!"project-null/1".equals(message.optString("protocol"))) return;
            String type = message.optString("type");
            JSONObject payload = message.optJSONObject("payload");
            if (payload == null) payload = new JSONObject();
            String eventName = payload.optString("event", "");
            String messageText = payload.optString("message", "");
            String id = message.optString("id", "");
            if ("paired".equals(type)) {
                runOnUiThread(() -> {
                    connection.setText("CONNECTÉ");
                    status.setText("Téléphone jumelé au compagnon.");
                    ackButton.setEnabled(true);
                    disconnectButton.setEnabled(true);
                });
            } else if ("event".equals(type)) {
                lastMessageId = id;
                final String display = eventName.isEmpty() ? "Événement reçu" : eventName.replace('_', ' ').toUpperCase();
                final String detail = messageText.isEmpty() ? display : display + "\n" + messageText;
                runOnUiThread(() -> { lastEvent.setText(detail); status.setText("Événement reçu du jeu."); });
            } else if ("revoked".equals(type) || "disconnect".equals(type)) {
                runOnUiThread(() -> { connection.setText("SESSION TERMINÉE"); status.setText("Le compagnon a fermé ou révoqué la session."); setDisconnected(); });
            } else if ("status".equals(type)) {
                runOnUiThread(() -> status.setText(messageText.isEmpty() ? "Statut reçu." : messageText));
            }
        } catch (Exception ignored) {
            runOnUiThread(() -> status.setText("Message reçu mais format JSON invalide."));
        }
    }

    private void send(String type, JSONObject payload) {
        WebSocket current = socket;
        if (current != null) sendOn(current, type, payload);
    }

    private void sendOn(WebSocket target, String type, JSONObject payload) {
        try {
            JSONObject envelope = new JSONObject();
            envelope.put("protocol", "project-null/1");
            envelope.put("type", type);
            envelope.put("id", UUID.randomUUID().toString());
            envelope.put("timestamp", System.currentTimeMillis() / 1000L);
            envelope.put("payload", payload);
            target.send(envelope.toString());
        } catch (Exception error) {
            runOnUiThread(() -> status.setText("Impossible de préparer le message."));
        }
    }

    private void disconnect() {
        WebSocket current = socket;
        socket = null;
        if (current != null) {
            sendOn(current, "disconnect", new JSONObject());
            current.close(1000, "User requested disconnect");
        }
        setDisconnected();
    }

    private void setDisconnected() {
        ackButton.setEnabled(false);
        disconnectButton.setEnabled(false);
        connectButton.setEnabled(true);
    }

    @Override protected void onDestroy() {
        disconnect();
        client.dispatcher().executorService().shutdown();
        client.connectionPool().evictAll();
        super.onDestroy();
    }

    private TextView label(String value) { return text(value, 13, 0xFFF2F0E8, true); }
    private TextView text(String value, int size, int color, boolean bold) {
        TextView view = new TextView(this);
        view.setText(value); view.setTextSize(size); view.setTextColor(color);
        if (bold) view.setTypeface(Typeface.DEFAULT, Typeface.BOLD);
        return view;
    }
    private EditText field(String hint) {
        EditText field = new EditText(this);
        field.setSingleLine(true); field.setHint(hint);
        field.setTextColor(0xFFFFFFFF); field.setHintTextColor(0xFF888888);
        return field;
    }
    private Button button(String value) {
        Button button = new Button(this); button.setText(value); button.setAllCaps(false);
        LinearLayout.LayoutParams params = new LinearLayout.LayoutParams(-1, -2);
        params.topMargin = dp(12); button.setLayoutParams(params); return button;
    }
    private int dp(int value) { return Math.round(value * getResources().getDisplayMetrics().density); }
}