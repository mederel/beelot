package fr.beelot.passkey

import android.app.Activity
import androidx.credentials.CreatePublicKeyCredentialRequest
import androidx.credentials.CreatePublicKeyCredentialResponse
import androidx.credentials.CredentialManager
import androidx.credentials.GetCredentialRequest
import androidx.credentials.GetPublicKeyCredentialOption
import androidx.credentials.PublicKeyCredential
import androidx.credentials.exceptions.CreateCredentialException
import androidx.credentials.exceptions.GetCredentialException
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import org.json.JSONObject

/**
 * Passkeys through Credential Manager (US-310). The server's options are `{"publicKey": {...}}`; Credential Manager
 * takes the inner object. Its answers are the JSON the server reads, so they go back as they are.
 */
@TauriPlugin
class PasskeyPlugin(private val activity: Activity) : Plugin(activity) {
    private val manager by lazy { CredentialManager.create(activity) }
    private val scope = CoroutineScope(Dispatchers.Main)

    @Command
    fun create(invoke: Invoke) {
        val options = invoke.getArgs().getString("options")
        if (options == null) {
            invoke.reject("No sign-up options")
            return
        }
        val publicKey = JSONObject(options).getJSONObject("publicKey").toString()
        scope.launch {
            try {
                val response = manager.createCredential(activity, CreatePublicKeyCredentialRequest(publicKey))
                    as CreatePublicKeyCredentialResponse
                invoke.resolve(JSObject().put("response", response.registrationResponseJson))
            } catch (error: CreateCredentialException) {
                invoke.reject(error.message ?: "The passkey was not made")
            }
        }
    }

    @Command
    fun get(invoke: Invoke) {
        val options = invoke.getArgs().getString("options")
        if (options == null) {
            invoke.reject("No sign-in options")
            return
        }
        val publicKey = JSONObject(options).getJSONObject("publicKey").toString()
        scope.launch {
            try {
                val result = manager.getCredential(
                    activity,
                    GetCredentialRequest(listOf(GetPublicKeyCredentialOption(publicKey))),
                )
                val credential = result.credential as PublicKeyCredential
                invoke.resolve(JSObject().put("response", credential.authenticationResponseJson))
            } catch (error: GetCredentialException) {
                invoke.reject(error.message ?: "The passkey was not used")
            }
        }
    }
}
