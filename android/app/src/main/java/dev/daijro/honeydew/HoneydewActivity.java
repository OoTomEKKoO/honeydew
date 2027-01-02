package dev.daijro.honeydew;

import android.Manifest;
import android.app.AlertDialog;
import android.app.NativeActivity;
import android.content.ClipData;
import android.content.ClipDescription;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.content.res.Configuration;
import android.database.Cursor;
import android.media.AudioAttributes;
import android.media.AudioDeviceCallback;
import android.media.AudioDeviceInfo;
import android.media.AudioFocusRequest;
import android.media.AudioManager;
import android.net.ConnectivityManager;
import android.net.Network;
import android.net.NetworkCapabilities;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.provider.DocumentsContract;
import android.provider.DocumentsContract.Document;
import android.provider.OpenableColumns;
import android.provider.Settings;
import android.text.InputType;
import android.view.DragAndDropPermissions;
import android.view.DragEvent;
import android.view.HapticFeedbackConstants;
import android.view.RoundedCorner;
import android.view.View;
import android.view.Window;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.widget.EditText;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.ConnectException;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.UnknownHostException;
import java.util.ArrayList;

public final class HoneydewActivity extends NativeActivity {
    static { System.loadLibrary("honeydew"); }

    private android.app.Dialog editorDialog;
    private EditText editorInput;
    private long activeRequestId;

    private static native void onTextResult(long requestId, String text, boolean accepted);
    private static native void onTextLive(long requestId, String text, int cursor);
    private static native void onKeyboard(int height);
    private static native void onDisplayDpi(float dpi);
    private static native int[] audioThreads();
    private static native float audioLoad();
    private static native void onCorners(int topLeft, int topRight, int bottomRight, int bottomLeft);
    private static native void onDocumentPicked(String path, String error);
    private static native void onFolderPicked(String files, String error);
    private static native void onFilesCopied(String error);
    private static native void onDragHover(float x, float y, boolean inside);
    private static native void onFilesDropped(String paths, float x, float y);
    private static native void onMic(boolean granted);
    private static native void onHeadphones(boolean on);
    private static native void onInterrupted();
    private static native void onLeaving();
    private static native void onBack();
    private static native void onLibraryFolderPicked(String path, String error);

    // Tells Android how long the sound's threads work on a buffer and how long they should (its performance hints,
    // Android 12 and up). Without it the system sees short work and clocks the processor down until the sound hardly gets
    // done in time (owner, 1.1.). It asks for no more speed than it takes: below TARGET nothing is raised, so the phone
    // stays cool with a small song.
    @android.annotation.TargetApi(Build.VERSION_CODES.S)
    private final class Tempo implements Runnable {
        // The share of a buffer's time the work should take, and a buffer's time as it is reported (ns).
        private static final float TARGET = 0.4f;
        private static final long BUFFER = 10_000_000L;
        private final android.os.Handler handler = new android.os.Handler(getMainLooper());
        private android.os.PerformanceHintManager.Session session;
        private int[] threads = {};

        void start() {
            stop();
            handler.post(this);
        }

        void stop() {
            handler.removeCallbacks(this);
            if (session != null) session.close();
            session = null;
            threads = new int[0];
        }

        @Override
        public void run() {
            float load = audioLoad();
            long next = load > 0.1f ? 50 : 500;
            try {
                int[] now = audioThreads();
                if (now != null && !java.util.Arrays.equals(now, threads)) {
                    if (session != null) session.close();
                    threads = now;
                    android.os.PerformanceHintManager hints =
                            getSystemService(android.os.PerformanceHintManager.class);
                    session = hints == null || now.length == 0
                            ? null : hints.createHintSession(now, (long) (TARGET * BUFFER));
                }
                if (session != null && load > 0) {
                    session.reportActualWorkDuration(Math.max(1, (long) (load * BUFFER)));
                }
            } catch (RuntimeException ignored) {
                // A thread that is just gone, or a phone without hints: the next turn tries again.
                session = null;
                threads = new int[0];
                next = 2000;
            }
            // Often only while there is something to do.
            handler.postDelayed(this, next);
        }
    }

    private Tempo tempo;

    private static final int OPEN_DOCUMENT = 1;
    private static final int OPEN_FOLDER = 2;
    private static final int RECORD_AUDIO = 3;
    private static final int LIBRARY_FOLDER = 4;
    private static final int READ_STORAGE = 5;
    private static final int OPEN_DOCUMENTS = 6;
    private long openLimit;
    private AudioFocusRequest focus;
    private volatile boolean quitting;

    // Headphones among the outputs go to Rust whenever a device comes or goes (and once at registration): monitoring
    // plays the microphone only in headphones, never through the speaker it would feed back from.
    private final AudioDeviceCallback outputs = new AudioDeviceCallback() {
        @Override
        public void onAudioDevicesAdded(AudioDeviceInfo[] devices) {
            onHeadphones(headphones());
        }

        @Override
        public void onAudioDevicesRemoved(AudioDeviceInfo[] devices) {
            onHeadphones(headphones());
        }
    };

    @Override
    protected void onCreate(Bundle state) {
        // Publish physical density before NativeActivity starts the Rust app thread.
        onDisplayDpi(getResources().getDisplayMetrics().xdpi);
        super.onCreate(state);
        hideSystemBars();
        installDrop();
        getSystemService(AudioManager.class).registerAudioDeviceCallback(outputs, null);
        // Back goes to the app (Android 13 and up; older ones send it as a key): it closes the topmost message, popup
        // or panel, and with none open it asks "Exit Honeydew?" (#147; see quit). Without it Android 16 left the app
        // with a message open.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT, HoneydewActivity::onBack);
        }
    }

    // Wired, USB or Bluetooth headphones. A Bluetooth headset's own mic needs a call link (SCO), so recording keeps
    // to the phone's mic then; a wired or USB headset's mic is Android's default input while it is plugged in.
    private boolean headphones() {
        for (AudioDeviceInfo device : getSystemService(AudioManager.class).getDevices(AudioManager.GET_DEVICES_OUTPUTS)) {
            switch (device.getType()) {
                case AudioDeviceInfo.TYPE_WIRED_HEADSET:
                case AudioDeviceInfo.TYPE_WIRED_HEADPHONES:
                case AudioDeviceInfo.TYPE_USB_HEADSET:
                case AudioDeviceInfo.TYPE_BLUETOOTH_A2DP:
                case AudioDeviceInfo.TYPE_BLE_HEADSET:
                    return true;
            }
        }
        return false;
    }

    // The inputs the Audio input setting lists, as "id\0label\0" pairs: the phone's mics, a wired headset's and USB
    // audio. A Bluetooth headset's mic is left out: it records only over a call link (SCO).
    public String inputs() {
        StringBuilder list = new StringBuilder();
        for (AudioDeviceInfo device : getSystemService(AudioManager.class).getDevices(AudioManager.GET_DEVICES_INPUTS)) {
            String label;
            switch (device.getType()) {
                case AudioDeviceInfo.TYPE_BUILTIN_MIC:
                    String at = device.getAddress();
                    label = at.isEmpty() || at.equals("bottom") ? "Built-in mic" : "Built-in mic (" + at + ")";
                    break;
                case AudioDeviceInfo.TYPE_WIRED_HEADSET:
                    label = "Headset mic";
                    break;
                case AudioDeviceInfo.TYPE_USB_DEVICE:
                case AudioDeviceInfo.TYPE_USB_HEADSET:
                case AudioDeviceInfo.TYPE_USB_ACCESSORY:
                    label = "USB: " + device.getProductName();
                    break;
                default:
                    continue;
            }
            list.append(device.getId()).append('\0').append(label).append('\0');
        }
        return list.toString();
    }

    // The microphone, the first time recording needs it: true when it is allowed already, else the system's question
    // shows and its answer goes to Rust (onMic).
    public boolean askMic() {
        if (checkSelfPermission(Manifest.permission.RECORD_AUDIO) == PackageManager.PERMISSION_GRANTED) return true;
        runOnUiThread(() -> requestPermissions(new String[] {Manifest.permission.RECORD_AUDIO}, RECORD_AUDIO));
        return false;
    }

    @Override
    public void onRequestPermissionsResult(int request, String[] permissions, int[] results) {
        if (request != RECORD_AUDIO) {
            super.onRequestPermissionsResult(request, permissions, results);
            return;
        }
        onMic(results.length > 0 && results[0] == PackageManager.PERMISSION_GRANTED);
    }

    // While a recording runs the app holds the audio focus, so other apps keep quiet, and a call or another app
    // taking it back ends the take (onInterrupted). A notification that only ducks does not.
    public void recording(boolean on) {
        runOnUiThread(() -> {
            AudioManager audio = getSystemService(AudioManager.class);
            if (focus != null) audio.abandonAudioFocusRequest(focus);
            focus = null;
            if (!on) return;
            AudioAttributes music = new AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build();
            focus = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN_TRANSIENT_EXCLUSIVE)
                    .setAudioAttributes(music)
                    .setOnAudioFocusChangeListener(change -> {
                        if (change == AudioManager.AUDIOFOCUS_LOSS || change == AudioManager.AUDIOFOCUS_LOSS_TRANSIENT) {
                            onInterrupted();
                        }
                    })
                    .build();
            if (audio.requestAudioFocus(focus) == AudioManager.AUDIOFOCUS_REQUEST_FAILED) onInterrupted();
        });
    }

    @Override
    protected void onResume() {
        super.onResume();
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S && tempo == null) tempo = new Tempo();
        if (tempo != null) tempo.start();
    }

    // Leaving the screen ends a take too: Android gives an app in the background silence for its microphone. Before
    // the app thread pauses, it writes the song's unsaved changes (onLeaving waits for that frame).
    @Override
    protected void onPause() {
        if (tempo != null) tempo.stop();
        // Once quitting, the app thread has ended and wrote what it keeps: no frame would answer.
        if (!quitting) onLeaving();
        super.onPause();
        onInterrupted();
    }

    // Immersive: the status and navigation bars stay hidden, so an edge touch can't press them; a swipe from the edge
    // shows them over the app for a moment. Applied again whenever the window has focus back (after a dialog, the
    // keyboard or the file picker).
    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) hideSystemBars();
        readCorners();
    }

    // The screen's rounded corners (Android 12 and up): the keys in the corners stand in by them. Read again whenever the
    // window has focus or turned.
    private void readCorners() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return;
        WindowInsets insets = getWindow().getDecorView().getRootWindowInsets();
        if (insets == null) return;
        onCorners(radius(insets, RoundedCorner.POSITION_TOP_LEFT), radius(insets, RoundedCorner.POSITION_TOP_RIGHT),
                radius(insets, RoundedCorner.POSITION_BOTTOM_RIGHT), radius(insets, RoundedCorner.POSITION_BOTTOM_LEFT));
    }

    private static int radius(WindowInsets insets, int position) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return 0;
        RoundedCorner corner = insets.getRoundedCorner(position);
        return corner == null ? 0 : corner.getRadius();
    }

    private void hideSystemBars() {
        Window window = getWindow();
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.setDecorFitsSystemWindows(false);
            WindowInsetsController controller = window.getInsetsController();
            if (controller == null) return;
            controller.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            controller.hide(WindowInsets.Type.systemBars());
        } else {
            window.getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                    | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_LAYOUT_STABLE);
        }
    }

    @Override
    public void onConfigurationChanged(Configuration configuration) {
        super.onConfigurationChanged(configuration);
        onDisplayDpi(getResources().getDisplayMetrics().xdpi);
        // The insets of the turned window come after this call.
        getWindow().getDecorView().post(this::readCorners);
    }

    // PR #87: the native side asks for an orientation (Settings' "Screen orientation") from its own thread; the window
    // turns on the UI thread only, as every other call from that side is posted (see editText and openDocument).
    public void requestOrientation(final int orientation) {
        runOnUiThread(() -> {
            if (isFinishing() || isDestroyed()) return;
            setRequestedOrientation(orientation);
        });
    }

    // NativeActivity's key events do not carry complete IME composition or pasted text.
    public void editText(long requestId, String text, boolean multiline) {
        runOnUiThread(() -> {
            if (isFinishing() || isDestroyed()) {
                onTextResult(requestId, text, false);
                return;
            }
            if (editorDialog != null) editorDialog.dismiss();

            EditText input = new EditText(this);
            input.setInputType(InputType.TYPE_CLASS_TEXT
                    | (multiline ? InputType.TYPE_TEXT_FLAG_MULTI_LINE : 0));
            input.setSingleLine(!multiline);
            input.setImeOptions(EditorInfo.IME_FLAG_NO_FULLSCREEN
                    | (multiline ? EditorInfo.IME_ACTION_NONE : EditorInfo.IME_ACTION_DONE));
            input.setText(text);
            input.setSelection(input.length());

            boolean[] accepted = {false};
            AlertDialog dialog = new AlertDialog.Builder(this)
                    .setTitle("Edit text")
                    .setView(input)
                    .setPositiveButton("Done", (whichDialog, whichButton) -> accepted[0] = true)
                    .setNegativeButton("Cancel", null)
                    .create();
            dialog.setOnDismissListener(whichDialog -> {
                if (editorDialog == dialog) {
                    editorDialog = null;
                    activeRequestId = 0;
                }
                onTextResult(requestId, input.getText().toString(), accepted[0]);
            });
            input.setOnEditorActionListener((view, action, event) -> {
                if (!multiline && action == EditorInfo.IME_ACTION_DONE) {
                    accepted[0] = true;
                    dialog.dismiss();
                    return true;
                }
                return false;
            });
            editorDialog = dialog;
            activeRequestId = requestId;
            dialog.show();
            input.requestFocus();
            dialog.getWindow().setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE
                    | WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE);
        });
    }

    // The keyboard types straight into the app's own field, with no visible dialog. A transparent window one pixel wide
    // holds the EditText the keyboard needs, takes no touch (taps go to the app below it) and reports every change at
    // once (onTextLive). It is as tall as the screen, so that it sees how much of it the keyboard takes (onKeyboard: the
    // app moves its field clear). Done hands the text back as accepted; Back only puts the keyboard away.
    public void editTextLive(long requestId, String text, boolean multiline) {
        runOnUiThread(() -> {
            if (isFinishing() || isDestroyed()) {
                onTextResult(requestId, text, false);
                return;
            }
            if (editorDialog != null) editorDialog.dismiss();

            EditText input = new EditText(this);
            input.setInputType(InputType.TYPE_CLASS_TEXT);
            input.setSingleLine(true);
            input.setImeOptions(EditorInfo.IME_FLAG_NO_FULLSCREEN | EditorInfo.IME_ACTION_DONE);
            input.setBackgroundColor(android.graphics.Color.TRANSPARENT);
            input.setText(text);
            input.setSelection(input.length());
            input.addTextChangedListener(new android.text.TextWatcher() {
                private int end;

                @Override
                public void beforeTextChanged(CharSequence s, int start, int count, int after) {}

                @Override
                public void onTextChanged(CharSequence s, int start, int before, int count) {
                    end = start + count;
                }

                @Override
                public void afterTextChanged(android.text.Editable s) {
                    // In letters as Rust counts them, not in Java's halves of one.
                    String text = s.toString();
                    onTextLive(requestId, text, text.codePointCount(0, Math.min(end, text.length())));
                }
            });

            android.app.Dialog dialog = new android.app.Dialog(this);
            dialog.requestWindowFeature(android.view.Window.FEATURE_NO_TITLE);
            dialog.setContentView(input, new android.view.ViewGroup.LayoutParams(1, 1));
            android.view.Window window = dialog.getWindow();
            if (window != null) {
                window.setBackgroundDrawable(new android.graphics.drawable.ColorDrawable(android.graphics.Color.TRANSPARENT));
                window.clearFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND);
                window.addFlags(WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL
                        | WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE);
                boolean sees = Build.VERSION.SDK_INT >= Build.VERSION_CODES.R;
                window.setLayout(1, sees ? WindowManager.LayoutParams.MATCH_PARENT : 1);
                window.setGravity(android.view.Gravity.TOP | android.view.Gravity.START);
                window.setSoftInputMode(WindowManager.LayoutParams.SOFT_INPUT_STATE_ALWAYS_VISIBLE
                        | (sees ? WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE
                                : WindowManager.LayoutParams.SOFT_INPUT_ADJUST_NOTHING));
                if (sees) {
                    WindowManager.LayoutParams lp = window.getAttributes();
                    lp.setFitInsetsTypes(0);
                    window.setAttributes(lp);
                    window.setDecorFitsSystemWindows(false);
                    int[] height = {0};
                    boolean[] came = {false};
                    window.getDecorView().setOnApplyWindowInsetsListener((view, insets) -> {
                        if (activeRequestId != requestId) return WindowInsets.CONSUMED;
                        height[0] = insets.getInsets(WindowInsets.Type.ime()).bottom;
                        onKeyboard(height[0]);
                        came[0] |= height[0] > 0;
                        // Put away with Back (not for a moment, while another keyboard is chosen): the field is left.
                        if (came[0] && height[0] == 0) {
                            view.postDelayed(() -> {
                                if (activeRequestId == requestId && height[0] == 0) dialog.dismiss();
                            }, 400);
                        }
                        return WindowInsets.CONSUMED;
                    });
                }
            }
            boolean[] accepted = {false};
            dialog.setOnDismissListener(whichDialog -> {
                if (editorDialog == dialog) {
                    editorDialog = null;
                    editorInput = null;
                    activeRequestId = 0;
                    onKeyboard(0);
                }
                onTextResult(requestId, input.getText().toString(), accepted[0]);
            });
            input.setOnEditorActionListener((view, action, event) -> {
                if (action == EditorInfo.IME_ACTION_DONE) {
                    accepted[0] = true;
                    dialog.dismiss();
                    return true;
                }
                return false;
            });
            editorDialog = dialog;
            editorInput = input;
            activeRequestId = requestId;
            dialog.show();
            input.requestFocus();
        });
    }

    // The cursor of the field typed into (editTextLive), or what is selected in it, from letter `from` up to `to`.
    public void selectText(long requestId, int from, int to) {
        runOnUiThread(() -> {
            if (editorInput == null || activeRequestId != requestId) return;
            String text = editorInput.getText().toString();
            int letters = text.codePointCount(0, text.length());
            editorInput.setSelection(text.offsetByCodePoints(0, Math.max(0, Math.min(from, letters))),
                    text.offsetByCodePoints(0, Math.max(0, Math.min(to, letters))));
        });
    }

    public void cancelTextEdit(long requestId) {
        runOnUiThread(() -> {
            if (editorDialog != null && activeRequestId == requestId) editorDialog.dismiss();
        });
    }

    // The system picker reaches every document provider (Downloads, Drive, USB). The pick is copied into the cache,
    // at most maxBytes + 1 bytes so the native reader can refuse an oversized file, and its path goes back to Rust.
    public void openDocument(long maxBytes) {
        runOnUiThread(() -> {
            openLimit = maxBytes;
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("*/*");
            try {
                startActivityForResult(intent, OPEN_DOCUMENT);
            } catch (RuntimeException e) {
                onDocumentPicked(null, String.valueOf(e.getMessage()));
            }
        });
    }

    // Files dragged in from another app (a file manager in split screen, Samsung DeX): Rust shows where they would land
    // while they hover, and imports them on the drop. Only drags that carry audio or other binary files are taken, never text.
    private void installDrop() {
        View root = findViewById(android.R.id.content);
        if (root == null) return;
        root.setOnDragListener((view, event) -> {
            switch (event.getAction()) {
                case DragEvent.ACTION_DRAG_STARTED:
                    return carriesFiles(event.getClipDescription());
                case DragEvent.ACTION_DRAG_ENTERED:
                case DragEvent.ACTION_DRAG_LOCATION:
                    onDragHover(event.getX(), event.getY(), true);
                    return true;
                case DragEvent.ACTION_DRAG_EXITED:
                case DragEvent.ACTION_DRAG_ENDED:
                    onDragHover(0f, 0f, false);
                    return true;
                case DragEvent.ACTION_DROP:
                    dropped(event);
                    return true;
                default:
                    return false;
            }
        });
    }

    private static boolean carriesFiles(ClipDescription description) {
        if (description == null) return false;
        for (int i = 0; i < description.getMimeTypeCount(); i++) {
            String type = description.getMimeType(i);
            if (type.startsWith("audio/") || type.startsWith("application/") || type.equals("*/*")) return true;
        }
        return false;
    }

    // The dropped files are copied into the cache (each in a folder of its own, so that equal names never meet) on their own
    // thread, and their paths go to Rust with where the drop was: Rust imports them like a drop on desktop.
    private void dropped(DragEvent event) {
        ClipData clip = event.getClipData();
        float x = event.getX(), y = event.getY();
        if (clip == null) {
            onDragHover(0f, 0f, false);
            return;
        }
        DragAndDropPermissions permissions = Build.VERSION.SDK_INT >= Build.VERSION_CODES.N
                ? requestDragAndDropPermissions(event) : null;
        ArrayList<Uri> uris = new ArrayList<>();
        for (int i = 0; i < clip.getItemCount(); i++) {
            Uri uri = clip.getItemAt(i).getUri();
            if (uri != null) uris.add(uri);
        }
        new Thread(() -> {
            StringBuilder paths = new StringBuilder();
            File root = new File(getCacheDir(), "dropped");
            deleteTree(root);
            for (int i = 0; i < uris.size(); i++) {
                try {
                    File dir = new File(root, String.valueOf(i));
                    if (!dir.isDirectory() && !dir.mkdirs()) continue;
                    File file = new File(dir, displayName(uris.get(i)));
                    try (InputStream in = getContentResolver().openInputStream(uris.get(i));
                         OutputStream out = new FileOutputStream(file)) {
                        if (in == null) continue;
                        copy(in, out, Long.MAX_VALUE);
                    }
                    paths.append(file.getPath()).append('\0');
                } catch (Exception ignored) {
                }
            }
            if (permissions != null) permissions.release();
            onFilesDropped(paths.toString(), x, y);
        }).start();
    }

    private static void deleteTree(File file) {
        File[] children = file.listFiles();
        if (children != null) for (File child : children) deleteTree(child);
        file.delete();
    }

    // SONGS `Import several files`: the system picker with several documents allowed. Their names and URIs go back as a
    // picked folder's files do (`\0`-ended pairs), and Rust copies them into the library by their types.
    public void openDocuments() {
        runOnUiThread(() -> {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT)
                    .addCategory(Intent.CATEGORY_OPENABLE)
                    .setType("*/*")
                    .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
            try {
                startActivityForResult(intent, OPEN_DOCUMENTS);
            } catch (RuntimeException e) {
                onFolderPicked(null, String.valueOf(e.getMessage()));
            }
        });
    }

    // SONGS `Import folder`: the system folder picker, which reaches Downloads, an SD card and other providers' folders.
    public void openFolder() {
        runOnUiThread(() -> {
            try {
                startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), OPEN_FOLDER);
            } catch (RuntimeException e) {
                onFolderPicked(null, String.valueOf(e.getMessage()));
            }
        });
    }

    // Library folders (#144, Rust `android::all_files_access`): the app may read the phone's whole storage, with All
    // files access from Android 11 up, the storage permission before.
    public boolean allFiles() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) return Environment.isExternalStorageManager();
        return checkSelfPermission(Manifest.permission.READ_EXTERNAL_STORAGE) == PackageManager.PERMISSION_GRANTED;
    }

    // The system's All files access screen for this app (else its list of apps), or before Android 11 the storage
    // permission's question. Rust reads the answer again as SETTINGS shows.
    public void askAllFiles() {
        runOnUiThread(() -> {
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
                requestPermissions(new String[] {Manifest.permission.READ_EXTERNAL_STORAGE}, READ_STORAGE);
                return;
            }
            Uri app = Uri.parse("package:" + getPackageName());
            try {
                startActivity(new Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION, app));
            } catch (RuntimeException e) {
                startActivity(new Intent(Settings.ACTION_MANAGE_ALL_FILES_ACCESS_PERMISSION));
            }
        });
    }

    // SETTINGS `Add folder` (#144): the system folder picker; the folder's path on the phone goes back to Rust.
    public void openLibraryFolder() {
        runOnUiThread(() -> {
            try {
                startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE), LIBRARY_FOLDER);
            } catch (RuntimeException e) {
                onLibraryFolderPicked(null, String.valueOf(e.getMessage()));
            }
        });
    }

    // A picked folder's path on the phone, from its document id in the system's storage provider ("primary:Music" is
    // the shared storage's Music, "1234-ABCD:Loops" an SD card's Loops); null for another provider's folder.
    private static String storagePath(Uri tree) {
        if (!"com.android.externalstorage.documents".equals(tree.getAuthority())) return null;
        String id = DocumentsContract.getTreeDocumentId(tree);
        int colon = id.indexOf(':');
        if (colon < 0) return null;
        String volume = id.substring(0, colon), rest = id.substring(colon + 1);
        String root = volume.equals("primary")
                ? Environment.getExternalStorageDirectory().getPath()
                : "/storage/" + volume;
        return rest.isEmpty() ? root : root + "/" + rest;
    }

    // The picked folder's files, listed on their own thread (a big folder takes a while), go back to Rust.
    private void folderPicked(Uri tree) {
        new Thread(() -> {
            try {
                String root = DocumentsContract.getTreeDocumentId(tree);
                String name = displayName(DocumentsContract.buildDocumentUriUsingTree(tree, root));
                StringBuilder files = new StringBuilder();
                list(tree, root, name + "/", 0, files);
                onFolderPicked(files.toString(), null);
            } catch (Exception e) {
                onFolderPicked(null, String.valueOf(e.getMessage()));
            }
        }).start();
    }

    // Appends the files below the document `id` of the picked `tree` (`path` is its own) to `files`: each one's path
    // from the picked folder's parent and its URI, each ending in '\0'. Hidden files and folders are left out, as the
    // import skips them, and so is anything more than 32 folders down (a link loop).
    private void list(Uri tree, String id, String path, int depth, StringBuilder files) {
        if (depth > 32) return;
        String[] columns = {Document.COLUMN_DOCUMENT_ID, Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE};
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(tree, id);
        try (Cursor c = getContentResolver().query(children, columns, null, null, null)) {
            while (c != null && c.moveToNext()) {
                String child = c.getString(0), name = part(c.getString(1));
                if (name.startsWith(".")) continue;
                if (Document.MIME_TYPE_DIR.equals(c.getString(2))) {
                    list(tree, child, path + name + "/", depth + 1, files);
                } else {
                    Uri uri = DocumentsContract.buildDocumentUriUsingTree(tree, child);
                    files.append(path).append(name).append('\0').append(uri).append('\0');
                }
            }
        }
    }

    // A folder import's copy, on its own thread: `files` alternates a document URI and the user file it becomes, each
    // ending in '\0'. The first file that fails stops it.
    public void copyFiles(String files) {
        String[] parts = files.split("\0");
        new Thread(() -> {
            try {
                for (int i = 0; i + 1 < parts.length; i += 2) copyFile(Uri.parse(parts[i]), new File(parts[i + 1]));
                onFilesCopied(null);
            } catch (Exception e) {
                onFilesCopied(String.valueOf(e.getMessage()));
            }
        }).start();
    }

    // Copies the document `from` to `to`, making its folder: whole or not at all (beside it first, then renamed).
    private void copyFile(Uri from, File to) throws IOException {
        File dir = to.getParentFile(), part = new File(dir, "." + to.getName() + ".part");
        if (!dir.isDirectory() && !dir.mkdirs()) throw new IOException(dir + ": the folder cannot be made");
        try (InputStream in = getContentResolver().openInputStream(from);
             OutputStream out = new FileOutputStream(part)) {
            if (in == null) throw new IOException(from + ": the file cannot be read");
            copy(in, out, Long.MAX_VALUE);
        } catch (IOException | RuntimeException e) {
            part.delete();
            throw e;
        }
        if (!part.renameTo(to)) {
            part.delete();
            throw new IOException(to + ": the file cannot be written");
        }
    }

    // Copies at most `left` bytes.
    private static void copy(InputStream in, OutputStream out, long left) throws IOException {
        byte[] buffer = new byte[1 << 16];
        for (int n; left > 0; left -= n) {
            n = in.read(buffer, 0, (int) Math.min(buffer.length, left));
            if (n < 0) break;
            out.write(buffer, 0, n);
        }
    }

    // SETTINGS `Open user folder` / `Open folder`: `path`, a folder in the user folder, in the system Files app through
    // HoneydewDocuments; else the folder picker open there; else a message with the path.
    public void showFolder(String path) {
        runOnUiThread(() -> {
            Uri uri = HoneydewDocuments.folderUri(this, path);
            Intent view = new Intent(Intent.ACTION_VIEW)
                    .setDataAndType(uri, DocumentsContract.Document.MIME_TYPE_DIR)
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION);
            Intent tree = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
                    .putExtra(DocumentsContract.EXTRA_INITIAL_URI, uri);
            for (Intent intent : new Intent[] {view, tree}) {
                try {
                    startActivity(intent);
                    return;
                } catch (RuntimeException ignored) {
                }
            }
            if (isFinishing() || isDestroyed()) return;
            new AlertDialog.Builder(this)
                    .setMessage("No app on this phone can open folders. The folder is " + path)
                    .setPositiveButton("OK", null)
                    .show();
        });
    }

    // Send (#72, Rust `android::share`): `paths`, files in the user folder each ending in '\0', to the system's chooser
    // as `type`, each by its document in HoneydewDocuments with a read grant only (the clip carries it to the app
    // picked). Returns why not, or null.
    public String share(String paths, String type) {
        ArrayList<Uri> uris = new ArrayList<>();
        for (String path : paths.split("\0")) {
            Uri uri = HoneydewDocuments.documentUri(this, path);
            if (uri == null) return path + ": not in the user folder";
            uris.add(uri);
        }
        Intent send = new Intent(uris.size() == 1 ? Intent.ACTION_SEND : Intent.ACTION_SEND_MULTIPLE)
                .setType(type)
                .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
        if (uris.size() == 1) send.putExtra(Intent.EXTRA_STREAM, uris.get(0));
        else send.putParcelableArrayListExtra(Intent.EXTRA_STREAM, uris);
        ClipData clip = ClipData.newRawUri(null, uris.get(0));
        for (int i = 1; i < uris.size(); i++) clip.addItem(new ClipData.Item(uris.get(i)));
        send.setClipData(clip);
        runOnUiThread(() -> startActivity(Intent.createChooser(send, null)));
        return null;
    }

    // The network the phone is on, for the sound library's download (Rust `update`): 0 none that reaches the internet,
    // 1 unmetered (Wi-Fi, Ethernet), 2 metered (mobile data, a hotspot).
    public int network() {
        ConnectivityManager connectivity = getSystemService(ConnectivityManager.class);
        Network network = connectivity.getActiveNetwork();
        NetworkCapabilities caps = network == null ? null : connectivity.getNetworkCapabilities(network);
        if (caps == null || !caps.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)) return 0;
        return connectivity.isActiveNetworkMetered() ? 2 : 1;
    }

    // A download for Rust (`update::get`), on Rust's worker thread, which it blocks: `url` (HTTPS, redirects followed)
    // into `path`, going on from the bytes the file holds. Returns why it failed ("offline" without a network), or null.
    public String download(String url, String path) {
        File file = new File(path);
        try {
            HttpURLConnection http = (HttpURLConnection) new URL(url).openConnection();
            http.setConnectTimeout(30000);
            http.setReadTimeout(60000);
            http.setRequestProperty("User-Agent", "Honeydew");
            long have = file.length();
            if (have > 0) http.setRequestProperty("Range", "bytes=" + have + "-");
            int code = http.getResponseCode();
            // A file that is whole already.
            if (code == 416 && have > 0) return null;
            if (code != 200 && code != 206) return "The server answered " + code + " (" + http.getResponseMessage() + ")";
            if (!"https".equals(http.getURL().getProtocol())) return "The download left HTTPS";
            try (InputStream in = http.getInputStream(); OutputStream out = new FileOutputStream(file, code == 206)) {
                copy(in, out, Long.MAX_VALUE);
            } finally {
                http.disconnect();
            }
            return null;
        } catch (UnknownHostException | ConnectException e) {
            return "offline";
        } catch (Exception e) {
            return String.valueOf(e.getMessage());
        }
    }

    // The bytes free for the app's files, before the sounds are copied out of the full APK (Rust `update`).
    public long usableSpace() {
        return getFilesDir().getUsableSpace();
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        if (request == LIBRARY_FOLDER) {
            Uri tree = result == RESULT_OK && data != null ? data.getData() : null;
            String path = tree == null ? null : storagePath(tree);
            if (tree == null) onLibraryFolderPicked(null, null);
            else if (path == null) onLibraryFolderPicked(null, "Pick a folder on the phone's storage or an SD card.");
            else onLibraryFolderPicked(path, null);
            return;
        }
        if (request == OPEN_DOCUMENTS) {
            ArrayList<Uri> uris = new ArrayList<>();
            if (result == RESULT_OK && data != null) {
                ClipData clip = data.getClipData();
                if (clip != null) {
                    for (int i = 0; i < clip.getItemCount(); i++) {
                        Uri uri = clip.getItemAt(i).getUri();
                        if (uri != null) uris.add(uri);
                    }
                } else if (data.getData() != null) {
                    uris.add(data.getData());
                }
            }
            if (uris.isEmpty()) {
                onFolderPicked(null, null);
                return;
            }
            new Thread(() -> {
                StringBuilder files = new StringBuilder();
                for (Uri uri : uris) {
                    files.append(displayName(uri)).append('\0').append(uri.toString()).append('\0');
                }
                onFolderPicked(files.toString(), null);
            }).start();
            return;
        }
        if (request != OPEN_DOCUMENT && request != OPEN_FOLDER) {
            super.onActivityResult(request, result, data);
            return;
        }
        Uri uri = result == RESULT_OK && data != null ? data.getData() : null;
        if (request == OPEN_FOLDER) {
            if (uri == null) onFolderPicked(null, null);
            else folderPicked(uri);
            return;
        }
        if (uri == null) {
            onDocumentPicked(null, null);
            return;
        }
        long limit = openLimit;
        new Thread(() -> {
            try {
                File dir = new File(getCacheDir(), "picked");
                File[] old = dir.listFiles();
                if (old != null) for (File f : old) f.delete();
                if (!dir.isDirectory() && !dir.mkdirs()) throw new java.io.IOException("No cache folder");
                File file = new File(dir, displayName(uri));
                try (InputStream in = getContentResolver().openInputStream(uri);
                     OutputStream out = new FileOutputStream(file)) {
                    if (in == null) throw new java.io.IOException("The file cannot be read");
                    copy(in, out, limit + 1);
                }
                onDocumentPicked(file.getPath(), null);
            } catch (Exception e) {
                onDocumentPicked(null, String.valueOf(e.getMessage()));
            }
        }).start();
    }

    // The provider's display name keeps the extension the importer goes by; never a path.
    private String displayName(Uri uri) {
        String name = null;
        String[] columns = {OpenableColumns.DISPLAY_NAME};
        try (Cursor c = getContentResolver().query(uri, columns, null, null, null)) {
            if (c != null && c.moveToFirst()) name = c.getString(0);
        } catch (RuntimeException ignored) {
        }
        if (name == null) name = uri.getLastPathSegment();
        name = part(name);
        return name.isEmpty() || name.equals(".") || name.equals("..") ? "file" : name;
    }

    // A provider's name as one part of a path: no separators, and no '\0' (the lists to Rust end their parts in it).
    private static String part(String name) {
        return name == null ? "" : name.replace('/', '_').replace('\\', '_').replace('\0', '_');
    }

    // Haptics (Rust `android::haptic`, `haptics::Kind`): one gesture of the interface each, felt like Android's own. The
    // pattern is composed from the motor's primitives (CLICK, TICK, LOW_TICK, rises, falls, thud) where it has them; a
    // primitive the motor lacks is replaced by a near one, and a phone without CLICK and TICK gets the system's touch
    // constants instead. All of it follows the phone's "touch vibration" setting. Called from the app thread. No
    // pattern begins with a rise (150 to 500 ms): what is felt first is the click, under the finger (owner, 1.1.).
    private int primitiveMask = -1;

    // The strength of every pattern, from Settings: 1 Soft, 2 Medium, 3 Hard, 4 Strong.
    private int hapticLevel = 2;

    public void haptic(int kind, int level) {
        try {
            hapticLevel = Math.max(1, Math.min(4, level));
            // The motor takes its orders from any thread; only the view's own constants need the UI thread.
            if (composeHaptic(kind)) return;
        } catch (RuntimeException ignored) {
            // No vibrator, or the system refused: a missing haptic is no error.
            return;
        }
        runOnUiThread(() -> getWindow().getDecorView().performHapticFeedback(hapticConstant(kind)));
    }

    // The primitives (bit = primitive id) this motor supports, asked once.
    private int primitives() {
        if (primitiveMask >= 0) return primitiveMask;
        int mask = 0;
        if (Build.VERSION.SDK_INT >= 30) {
            android.os.Vibrator vibrator = getSystemService(android.os.Vibrator.class);
            if (vibrator != null) {
                for (int id = 1; id <= 8; id++) {
                    if (vibrator.areAllPrimitivesSupported(id)) mask |= 1 << id;
                }
            }
        }
        primitiveMask = mask;
        return mask;
    }

    // Adds a primitive, or the nearest one the motor has. Returns false when it has none of them.
    private boolean addPrimitive(android.os.VibrationEffect.Composition c, int id, float scale, int delay) {
        final int mask = primitives();
        // The strength: a factor on every primitive's scale; at Strong a tick becomes a click and a low tick a tick.
        final float[] factor = {0f, 0.55f, 0.8f, 1.1f, 1.5f};
        scale = Math.min(1.0f, scale * factor[hapticLevel]);
        if (hapticLevel == 4) {
            if (id == 8) id = 7;
            else if (id == 7) id = 1;
        }
        // The stand-ins: thud -> click, rises -> tick, fall -> low tick, spin -> tick, low tick -> tick.
        final int[][] near = {{}, {1, 7}, {2, 1, 7}, {3, 7}, {4, 7, 1}, {5, 7, 1}, {6, 8, 7}, {7, 1}, {8, 7, 1}};
        for (int candidate : near[id]) {
            if ((mask >> candidate & 1) == 1) {
                c.addPrimitive(candidate, scale, delay);
                return true;
            }
        }
        return false;
    }

    // The feels the owner chose by hand (1.1.), as they were felt: how long the motor is on, off, on ... (ms) at Strong.
    // Null: none was chosen, the kind keeps its composition. Every push is short, as a motor that runs on hums (2.1.).
    private static long[] chosenHaptic(int kind) {
        switch (kind) {
            case 0: return new long[] {4}; // a knob's step
            case 1: return new long[] {8}; // its stop
            case 2: return new long[] {10}; // a key, a pad
            case 3: return new long[] {11, 32, 15}; // on
            case 4: return new long[] {12}; // off
            case 7: // an action done, a menu
            case 17: return new long[] {16}; // a button
            case 8: return new long[] {13, 48, 13}; // not possible
            case 9: return new long[] {22}; // a long press
            case 13: return new long[] {14, 30, 20}; // Play
            case 14: return new long[] {20}; // Stop
            case 15: return new long[] {12, 22, 15}; // a window falls into place
            case 16: return new long[] {8}; // a row of a list
            default: return null;
        }
    }

    // Plays the chosen feel. The weaker settings are softer, or shorter where the motor knows only one strength.
    private boolean chosen(android.os.Vibrator vibrator, int kind) {
        final long[] feel = chosenHaptic(kind);
        if (feel == null) return false;
        final float[] strength = {0f, 0.4f, 0.6f, 0.8f, 1f};
        final boolean soft = vibrator.hasAmplitudeControl();
        final long[] times = new long[feel.length];
        final int[] power = new int[feel.length];
        for (int i = 0; i < feel.length; i++) {
            final boolean on = i % 2 == 0;
            times[i] = on && !soft ? Math.max(1, Math.round(feel[i] * strength[hapticLevel])) : feel[i];
            power[i] = !on ? 0 : soft ? Math.round(255 * strength[hapticLevel]) : 255;
        }
        vibrator.vibrate(android.os.VibrationEffect.createWaveform(times, power, -1));
        return true;
    }

    private boolean composeHaptic(int kind) {
        if (Build.VERSION.SDK_INT < 30) return false;
        // The phone's own switch for touch vibration.
        if (Settings.System.getInt(getContentResolver(), Settings.System.HAPTIC_FEEDBACK_ENABLED, 1) == 0) return true;
        android.os.Vibrator vibrator = getSystemService(android.os.Vibrator.class);
        if (vibrator == null) return false;
        if (vibrator.hasVibrator() && chosen(vibrator, kind)) return true;
        final int mask = primitives();
        // CLICK and TICK are the minimum: without them the constants are the better choice.
        if ((mask >> 1 & 1) == 0 || (mask >> 7 & 1) == 0) return false;
        android.os.VibrationEffect.Composition c = android.os.VibrationEffect.startComposition();
        // Primitive ids: 1 click, 2 thud, 3 spin, 4 quick rise, 5 slow rise, 6 quick fall, 7 tick, 8 low tick.
        boolean ok;
        switch (kind) {
            case 0: ok = addPrimitive(c, 8, 0.7f, 0); break;
            case 1: ok = addPrimitive(c, 7, 0.9f, 0); break;
            case 2: ok = addPrimitive(c, 1, 0.35f, 0); break;
            case 3: ok = addPrimitive(c, 8, 0.5f, 0) && addPrimitive(c, 7, 0.85f, 35); break;
            case 4: ok = addPrimitive(c, 7, 0.85f, 0) && addPrimitive(c, 8, 0.4f, 35); break;
            case 5: ok = addPrimitive(c, 1, 0.55f, 0); break;
            case 6: ok = addPrimitive(c, 7, 0.65f, 0) && addPrimitive(c, 6, 0.3f, 15); break;
            case 7: ok = addPrimitive(c, 1, 1.0f, 0); break;
            case 8: ok = addPrimitive(c, 2, 0.7f, 0) && addPrimitive(c, 2, 0.5f, 70); break;
            case 9: ok = addPrimitive(c, 1, 0.9f, 0) && addPrimitive(c, 2, 0.5f, 25); break;
            case 10: ok = addPrimitive(c, 1, 0.8f, 0)
                    && addPrimitive(c, 7, 0.5f, 80) && addPrimitive(c, 8, 0.3f, 70); break;
            case 11: ok = addPrimitive(c, 1, 0.6f, 0) && addPrimitive(c, 7, 0.35f, 60); break;
            case 12: ok = addPrimitive(c, 7, 0.4f, 0) && addPrimitive(c, 7, 0.55f, 40)
                    && addPrimitive(c, 7, 0.7f, 40) && addPrimitive(c, 1, 0.9f, 40); break;
            case 13: ok = addPrimitive(c, 1, 1.0f, 0) && addPrimitive(c, 7, 0.6f, 40); break;
            case 14: ok = addPrimitive(c, 1, 0.9f, 0) && addPrimitive(c, 6, 0.4f, 20); break;
            case 15: ok = addPrimitive(c, 1, 0.95f, 0) && addPrimitive(c, 2, 0.45f, 25); break;
            default: ok = false;
        }
        if (!ok) return false;
        vibrator.vibrate(c.compose());
        return true;
    }

    // The system's constants for a kind, where the motor cannot compose it.
    private int hapticConstant(int kind) {
        final int sdk = Build.VERSION.SDK_INT;
        switch (kind) {
            case 0:
            case 12:
            case 16:
                return sdk >= 34 ? HapticFeedbackConstants.SEGMENT_FREQUENT_TICK
                        : sdk >= 27 ? HapticFeedbackConstants.TEXT_HANDLE_MOVE : HapticFeedbackConstants.CLOCK_TICK;
            case 1:
                return sdk >= 34 ? HapticFeedbackConstants.SEGMENT_TICK : HapticFeedbackConstants.CLOCK_TICK;
            case 2:
            case 17:
                return HapticFeedbackConstants.KEYBOARD_TAP;
            case 3:
                return sdk >= 34 ? HapticFeedbackConstants.TOGGLE_ON : HapticFeedbackConstants.VIRTUAL_KEY;
            case 4:
                return sdk >= 34 ? HapticFeedbackConstants.TOGGLE_OFF : HapticFeedbackConstants.CLOCK_TICK;
            case 5:
                return sdk >= 34 ? HapticFeedbackConstants.DRAG_START
                        : sdk >= 30 ? HapticFeedbackConstants.GESTURE_START : HapticFeedbackConstants.VIRTUAL_KEY;
            case 6:
                return sdk >= 30 ? HapticFeedbackConstants.GESTURE_END : HapticFeedbackConstants.CLOCK_TICK;
            case 8:
                return sdk >= 30 ? HapticFeedbackConstants.REJECT : HapticFeedbackConstants.LONG_PRESS;
            case 9:
                return HapticFeedbackConstants.LONG_PRESS;
            case 11:
                return HapticFeedbackConstants.VIRTUAL_KEY;
            default:
                // Confirm, Expand, Play, Stop: the strongest the system offers.
                return sdk >= 30 ? HapticFeedbackConstants.CONFIRM : HapticFeedbackConstants.LONG_PRESS;
        }
    }

    // Exit (#147, Rust `android::quit`): the app closed (Back's "Exit Honeydew?", after the song's autosave) or failed to
    // start, so the activity finishes with its task, and the process ends once it is destroyed: the app thread starts
    // once per process (winit makes one event loop per process), so a cached process could not start the app again.
    // The focus the finish takes away ends the app thread's loop; should it not, the process ends 3 s later anyway,
    // as everything is written.
    public void quit() {
        quitting = true;
        runOnUiThread(this::finishAndRemoveTask);
        Thread backstop = new Thread(() -> {
            try {
                Thread.sleep(3000);
            } catch (InterruptedException ignored) {
            }
            System.exit(0);
        });
        backstop.setDaemon(true);
        backstop.start();
    }

    @Override
    protected void onDestroy() {
        if (editorDialog != null) editorDialog.dismiss();
        getSystemService(AudioManager.class).unregisterAudioDeviceCallback(outputs);
        super.onDestroy();
        onDisplayDpi(0);
        // Always, not only as it quits: the app thread starts once per process, so an activity Android destroyed and makes
        // anew in this one would find no app, a black window (owner, 31.12.). Everything was written in onPause; the new
        // process opens the song and the windows again.
        System.exit(0);
    }
}
