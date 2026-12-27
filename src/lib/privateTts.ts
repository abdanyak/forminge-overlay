import { API_BASE } from '../api';

export interface TtsJob {
  text: string;
  lang: 'id' | 'en';
  volume: number;
  rate: number;
  sinkId?: string;
}

class PrivateTtsQueue {
  private queue: TtsJob[] = [];
  private playing = false;
  private currentAudio: HTMLAudioElement | null = null;
  private paused = false;
  private lastPlayedAt = 0;

  enqueue(job: TtsJob, cooldownMs = 0) {
    const clean = job.text.trim();
    if (!clean) return;
    const now = Date.now();
    if (cooldownMs > 0 && now - this.lastPlayedAt < cooldownMs && this.queue.length >= 2) {
      return;
    }
    if (this.queue.length >= 12) {
      this.queue.shift();
    }
    this.queue.push({ ...job, text: clean });
    if (!this.paused) void this.drain();
  }

  setPaused(next: boolean) {
    this.paused = next;
    if (next) {
      this.stopCurrent();
    } else {
      void this.drain();
    }
  }

  clear() {
    this.queue = [];
    this.stopCurrent();
  }

  private stopCurrent() {
    if (this.currentAudio) {
      try {
        this.currentAudio.pause();
        this.currentAudio.src = '';
      } catch {
        // ignore
      }
      this.currentAudio = null;
    }
    try {
      window.speechSynthesis?.cancel();
    } catch {
      // ignore
    }
    this.playing = false;
  }

  private async drain() {
    if (this.playing || this.paused) return;
    const next = this.queue.shift();
    if (!next) return;
    this.playing = true;
    this.lastPlayedAt = Date.now();

    try {
      await this.playOne(next);
    } catch {
      // fallback to browser speechSynthesis if backend TTS is offline
      await this.playSpeechFallback(next);
    } finally {
      this.playing = false;
      this.currentAudio = null;
      if (!this.paused && this.queue.length > 0) {
        void this.drain();
      }
    }
  }

  private async playOne(job: TtsJob): Promise<void> {
    const url = `${API_BASE}/api/tts/speak?lang=${encodeURIComponent(job.lang)}&text=${encodeURIComponent(job.text)}`;
    const audio = new Audio(url);
    audio.volume = Math.max(0, Math.min(1, job.volume));
    audio.playbackRate = Math.max(0.6, Math.min(1.6, job.rate));

    const audioWithSink = audio as HTMLAudioElement & {
      setSinkId?: (id: string) => Promise<void>;
    };
    if (job.sinkId && typeof audioWithSink.setSinkId === 'function') {
      try {
        await audioWithSink.setSinkId(job.sinkId);
      } catch {
        // fall back to default output device if chosen sink disappeared
      }
    }

    this.currentAudio = audio;
    await new Promise<void>((resolve, reject) => {
      audio.addEventListener('ended', () => resolve(), { once: true });
      audio.addEventListener('error', () => reject(new Error('audio error')), { once: true });
      void audio.play().catch(reject);
    });
  }

  private playSpeechFallback(job: TtsJob): Promise<void> {
    if (typeof window === 'undefined' || !('speechSynthesis' in window)) {
      return Promise.resolve();
    }
    return new Promise<void>((resolve) => {
      try {
        const u = new SpeechSynthesisUtterance(job.text);
        u.lang = job.lang === 'en' ? 'en-US' : 'id-ID';
        u.volume = Math.max(0, Math.min(1, job.volume));
        u.rate = Math.max(0.6, Math.min(1.6, job.rate));
        u.onend = () => resolve();
        u.onerror = () => resolve();
        window.speechSynthesis.speak(u);
      } catch {
        resolve();
      }
    });
  }
}

export const privateTts = new PrivateTtsQueue();
